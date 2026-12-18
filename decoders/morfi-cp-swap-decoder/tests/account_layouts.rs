//! Every CP-Swap account discriminator matches its Anchor `sha256("account:<Name>")[..8]`
//! hash and agrees with `AmmConfig::DISCRIMINATOR`.

use {
    carbon_morfi_cp_swap_decoder::layout::{
        account_discriminators, AccountLayout, ACCOUNT_LAYOUTS,
    },
    sha2::{Digest, Sha256},
    std::collections::HashSet,
};

#[test]
fn every_account_layout_matches_its_anchor_discriminator() {
    let named_constants = [
        ("AmmConfig", account_discriminators::AMM_CONFIG),
        (
            "ObservationState",
            account_discriminators::OBSERVATION_STATE,
        ),
        ("PoolState", account_discriminators::POOL_STATE),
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
    let amm_config = account_discriminators::AMM_CONFIG;
    for len in 0..8 {
        assert_eq!(AccountLayout::for_data(&amm_config[..len]), None);
    }

    let mut unknown = amm_config;
    unknown[0] ^= 0xff;
    assert_eq!(AccountLayout::for_data(&unknown), None);
    assert_eq!(AccountLayout::named("UnknownAccount"), None);
}

#[cfg(feature = "decoder")]
#[test]
fn amm_config_reuses_layout_discriminator_and_keeps_trailing_byte_compat() {
    use {
        carbon_core::deserialize::CarbonDeserialize,
        carbon_morfi_cp_swap_decoder::accounts::AmmConfig,
    };

    assert_eq!(AmmConfig::DISCRIMINATOR, account_discriminators::AMM_CONFIG);
    assert_eq!(
        <AmmConfig as CarbonDeserialize>::DISCRIMINATOR,
        account_discriminators::AMM_CONFIG
    );

    let mut data = AmmConfig::DISCRIMINATOR.to_vec();
    data.resize(227 + 4, 0);
    assert!(AmmConfig::deserialize(&data).is_some());

    data[0] ^= 1;
    assert!(AmmConfig::deserialize(&data).is_none());
}

fn anchor_account_discriminator(name: &str) -> [u8; 8] {
    let digest = Sha256::digest(format!("account:{name}"));
    digest[..8].try_into().expect("sha256 digest is 32 bytes")
}
