//! Discriminator table of the Morfi CP-Swap program accounts.

use super::account_discriminators;

/// ABI name and Anchor discriminator of a CP-Swap program account.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AccountLayout {
    pub name: &'static str,
    pub discriminator: [u8; 8],
}

impl AccountLayout {
    /// Finds a CP-Swap account layout by its ABI name.
    #[must_use]
    pub fn named(name: &str) -> Option<&'static Self> {
        ACCOUNT_LAYOUTS.iter().find(|layout| layout.name == name)
    }

    /// Finds the CP-Swap account layout whose discriminator starts `data`.
    #[must_use]
    pub fn for_data(data: &[u8]) -> Option<&'static Self> {
        let discriminator = data.get(..8)?;
        ACCOUNT_LAYOUTS
            .iter()
            .find(|layout| layout.discriminator == discriminator)
    }
}

/// Every Morfi CP-Swap program account.
pub const ACCOUNT_LAYOUTS: &[AccountLayout] = &[
    AccountLayout {
        name: "AmmConfig",
        discriminator: account_discriminators::AMM_CONFIG,
    },
    AccountLayout {
        name: "ObservationState",
        discriminator: account_discriminators::OBSERVATION_STATE,
    },
    AccountLayout {
        name: "PoolState",
        discriminator: account_discriminators::POOL_STATE,
    },
];
