//! Every Markets account discriminator matches its Anchor `sha256("account:<Name>")[..8]`
//! hash and agrees with the decoded config account types.

use {
    carbon_morfi_markets_decoder::layout::{accounts, AccountLayout, ACCOUNT_LAYOUTS},
    std::collections::HashSet,
};

#[test]
fn every_account_layout_matches_its_anchor_discriminator() {
    assert_eq!(
        sha256(b"abc"),
        [
            0xba, 0x78, 0x16, 0xbf, 0x8f, 0x01, 0xcf, 0xea, 0x41, 0x41, 0x40, 0xde, 0x5d, 0xae,
            0x22, 0x23, 0xb0, 0x03, 0x61, 0xa3, 0x96, 0x17, 0x7a, 0x9c, 0xb4, 0x10, 0xff, 0x61,
            0xf2, 0x00, 0x15, 0xad,
        ],
        "NIST FIPS 180-4 SHA-256 vector"
    );

    let named_constants = [
        ("AdminConfig", accounts::ADMIN_CONFIG),
        ("ConvictionMarketConfig", accounts::CONVICTION_MARKET_CONFIG),
        ("EventSchedule", accounts::EVENT_SCHEDULE),
        ("Gift", accounts::GIFT),
        ("GiftConfig", accounts::GIFT_CONFIG),
        ("Market", accounts::MARKET),
        ("MarketRewards", accounts::MARKET_REWARDS),
        ("StockAllocation", accounts::STOCK_ALLOCATION),
        ("TimedMarketConfig", accounts::TIMED_MARKET_CONFIG),
        ("UserPositions", accounts::USER_POSITIONS),
    ];
    assert_eq!(ACCOUNT_LAYOUTS.len(), named_constants.len());

    let mut names = HashSet::new();
    let mut discriminators = HashSet::new();
    for (name, constant) in named_constants {
        assert!(names.insert(name), "duplicate account name {name}");
        assert!(
            discriminators.insert(constant),
            "duplicate discriminator for {name}"
        );

        let expected = anchor_account_discriminator(name);
        assert_eq!(constant, expected, "{name} constant");

        let layout = AccountLayout::named(name).expect(name);
        assert_eq!(layout.name, name);
        assert_eq!(layout.discriminator, expected, "{name} table entry");
        assert_eq!(AccountLayout::for_data(&constant), Some(layout));

        let mut with_body = constant.to_vec();
        with_body.extend_from_slice(&[0xaa; 16]);
        assert_eq!(AccountLayout::for_data(&with_body), Some(layout));
    }
}

#[test]
fn account_layout_lookup_rejects_short_and_unknown_inputs() {
    let market = accounts::MARKET;
    for len in 0..8 {
        assert_eq!(AccountLayout::for_data(&market[..len]), None);
    }

    let mut unknown = market;
    unknown[0] ^= 0xff;
    assert_eq!(AccountLayout::for_data(&unknown), None);
    assert_eq!(AccountLayout::named("UnknownAccount"), None);
}

#[cfg(feature = "decoder")]
#[test]
fn decoded_config_accounts_reuse_layout_discriminators() {
    use {
        carbon_core::deserialize::CarbonDeserialize,
        carbon_morfi_markets_decoder::current::{
            AdminConfig, ConvictionMarketConfig, GiftConfig, TimedMarketConfig,
        },
    };

    assert_eq!(AdminConfig::DISCRIMINATOR, accounts::ADMIN_CONFIG);
    assert_eq!(
        <AdminConfig as CarbonDeserialize>::DISCRIMINATOR,
        accounts::ADMIN_CONFIG
    );
    assert_eq!(GiftConfig::DISCRIMINATOR, accounts::GIFT_CONFIG);
    assert_eq!(
        <GiftConfig as CarbonDeserialize>::DISCRIMINATOR,
        accounts::GIFT_CONFIG
    );
    assert_eq!(
        ConvictionMarketConfig::DISCRIMINATOR,
        accounts::CONVICTION_MARKET_CONFIG
    );
    assert_eq!(
        <ConvictionMarketConfig as CarbonDeserialize>::DISCRIMINATOR,
        accounts::CONVICTION_MARKET_CONFIG
    );
    assert_eq!(
        TimedMarketConfig::DISCRIMINATOR,
        accounts::TIMED_MARKET_CONFIG
    );
    assert_eq!(
        <TimedMarketConfig as CarbonDeserialize>::DISCRIMINATOR,
        accounts::TIMED_MARKET_CONFIG
    );
}

fn anchor_account_discriminator(name: &str) -> [u8; 8] {
    let digest = sha256(format!("account:{name}").as_bytes());
    let mut discriminator = [0_u8; 8];
    discriminator.copy_from_slice(&digest[..8]);
    discriminator
}

/// Self-contained FIPS 180-4 SHA-256 so this test runs under `--no-default-features`
/// without adding crate dependencies.
fn sha256(input: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];

    let mut state: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];

    let mut padded = input.to_vec();
    padded.push(0x80);
    while padded.len() % 64 != 56 {
        padded.push(0);
    }
    let bit_len = (input.len() as u64) * 8;
    padded.extend_from_slice(&bit_len.to_be_bytes());

    for block in padded.chunks_exact(64) {
        let mut w = [0_u32; 64];
        for (index, word) in block.chunks_exact(4).enumerate() {
            w[index] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }

        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = state;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = h
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }

        for (slot, delta) in state.iter_mut().zip([a, b, c, d, e, f, g, h]) {
            *slot = slot.wrapping_add(delta);
        }
    }

    let mut digest = [0_u8; 32];
    for (chunk, word) in digest.chunks_exact_mut(4).zip(state) {
        chunk.copy_from_slice(&word.to_be_bytes());
    }
    digest
}
