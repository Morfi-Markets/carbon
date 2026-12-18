//! Every Markets account discriminator matches its Anchor `sha256("account:<Name>")[..8]`
//! hash and agrees with the decoded config account types.

use {
    carbon_morfi_markets_decoder::layout::{
        account_discriminators, AccountLayout, ACCOUNT_LAYOUTS,
    },
    sha2::{Digest, Sha256},
    std::collections::HashSet,
};

#[test]
fn every_account_layout_matches_its_anchor_discriminator() {
    let named_constants = [
        ("AdminConfig", account_discriminators::ADMIN_CONFIG),
        (
            "ConvictionMarketConfig",
            account_discriminators::CONVICTION_MARKET_CONFIG,
        ),
        ("EventSchedule", account_discriminators::EVENT_SCHEDULE),
        ("Gift", account_discriminators::GIFT),
        ("GiftConfig", account_discriminators::GIFT_CONFIG),
        ("Market", account_discriminators::MARKET),
        ("MarketRegistry", account_discriminators::MARKET_REGISTRY),
        ("MarketRewards", account_discriminators::MARKET_REWARDS),
        ("MarketTombstone", account_discriminators::MARKET_TOMBSTONE),
        ("StockAllocation", account_discriminators::STOCK_ALLOCATION),
        (
            "TimedMarketConfig",
            account_discriminators::TIMED_MARKET_CONFIG,
        ),
        ("UserPositions", account_discriminators::USER_POSITIONS),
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
    let market = account_discriminators::MARKET;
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

    assert_eq!(
        AdminConfig::DISCRIMINATOR,
        account_discriminators::ADMIN_CONFIG
    );
    assert_eq!(
        <AdminConfig as CarbonDeserialize>::DISCRIMINATOR,
        account_discriminators::ADMIN_CONFIG
    );
    assert_eq!(
        GiftConfig::DISCRIMINATOR,
        account_discriminators::GIFT_CONFIG
    );
    assert_eq!(
        <GiftConfig as CarbonDeserialize>::DISCRIMINATOR,
        account_discriminators::GIFT_CONFIG
    );
    assert_eq!(
        ConvictionMarketConfig::DISCRIMINATOR,
        account_discriminators::CONVICTION_MARKET_CONFIG
    );
    assert_eq!(
        <ConvictionMarketConfig as CarbonDeserialize>::DISCRIMINATOR,
        account_discriminators::CONVICTION_MARKET_CONFIG
    );
    assert_eq!(
        TimedMarketConfig::DISCRIMINATOR,
        account_discriminators::TIMED_MARKET_CONFIG
    );
    assert_eq!(
        <TimedMarketConfig as CarbonDeserialize>::DISCRIMINATOR,
        account_discriminators::TIMED_MARKET_CONFIG
    );
}

fn anchor_account_discriminator(name: &str) -> [u8; 8] {
    let digest = Sha256::digest(format!("account:{name}"));
    digest[..8].try_into().expect("sha256 digest is 32 bytes")
}
