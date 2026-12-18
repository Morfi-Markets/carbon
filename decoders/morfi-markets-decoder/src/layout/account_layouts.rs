//! Discriminator table of the current Markets program accounts.

use super::account_discriminators;

/// ABI name and Anchor discriminator of a current program account.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AccountLayout {
    pub name: &'static str,
    pub discriminator: [u8; 8],
}

impl AccountLayout {
    /// Finds a current account layout by its ABI name.
    #[must_use]
    pub fn named(name: &str) -> Option<&'static Self> {
        ACCOUNT_LAYOUTS.iter().find(|layout| layout.name == name)
    }

    /// Finds the current account layout whose discriminator starts `data`.
    #[must_use]
    pub fn for_data(data: &[u8]) -> Option<&'static Self> {
        let discriminator = data.get(..8)?;
        ACCOUNT_LAYOUTS
            .iter()
            .find(|layout| layout.discriminator == discriminator)
    }
}

/// Every current Markets program account, including `MarketRegistry` and
/// `MarketTombstone` which are omitted from the Anchor IDL.
pub const ACCOUNT_LAYOUTS: &[AccountLayout] = &[
    AccountLayout {
        name: "AdminConfig",
        discriminator: account_discriminators::ADMIN_CONFIG,
    },
    AccountLayout {
        name: "ConvictionMarketConfig",
        discriminator: account_discriminators::CONVICTION_MARKET_CONFIG,
    },
    AccountLayout {
        name: "EventSchedule",
        discriminator: account_discriminators::EVENT_SCHEDULE,
    },
    AccountLayout {
        name: "Gift",
        discriminator: account_discriminators::GIFT,
    },
    AccountLayout {
        name: "GiftConfig",
        discriminator: account_discriminators::GIFT_CONFIG,
    },
    AccountLayout {
        name: "Market",
        discriminator: account_discriminators::MARKET,
    },
    AccountLayout {
        name: "MarketRegistry",
        discriminator: account_discriminators::MARKET_REGISTRY,
    },
    AccountLayout {
        name: "MarketRewards",
        discriminator: account_discriminators::MARKET_REWARDS,
    },
    AccountLayout {
        name: "MarketTombstone",
        discriminator: account_discriminators::MARKET_TOMBSTONE,
    },
    AccountLayout {
        name: "StockAllocation",
        discriminator: account_discriminators::STOCK_ALLOCATION,
    },
    AccountLayout {
        name: "TimedMarketConfig",
        discriminator: account_discriminators::TIMED_MARKET_CONFIG,
    },
    AccountLayout {
        name: "UserPositions",
        discriminator: account_discriminators::USER_POSITIONS,
    },
];
