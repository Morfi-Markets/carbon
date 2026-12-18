//! Discriminators and ordered account names of CP-Swap instructions,
//! and discriminators of CP-Swap program accounts.

pub mod account_discriminators;
mod account_layouts;
pub use account_layouts::{AccountLayout, ACCOUNT_LAYOUTS};

/// ABI name, discriminator, and ordered account names of an instruction.
///
/// Use it to read an instruction layout without instruction data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct InstructionLayout {
    pub name: &'static str,
    pub discriminator: [u8; 8],
    pub account_names: &'static [&'static str],
}

impl InstructionLayout {
    /// Finds a CP-Swap instruction layout by its ABI name.
    #[must_use]
    pub fn named(name: &str) -> Option<&'static Self> {
        INSTRUCTION_LAYOUTS
            .iter()
            .find(|layout| layout.name == name)
    }

    /// Finds the CP-Swap instruction layout whose discriminator starts `data`.
    #[must_use]
    pub fn for_data(data: &[u8]) -> Option<&'static Self> {
        let discriminator = data.get(..8)?;
        INSTRUCTION_LAYOUTS
            .iter()
            .find(|layout| layout.discriminator == discriminator)
    }

    /// Finds the position of an account in the instruction account list.
    ///
    /// It is a `const fn`, so a consumer can hold a position in a constant.
    #[must_use]
    pub const fn position(&self, account: &str) -> Option<usize> {
        let mut index = 0;
        while index < self.account_names.len() {
            if same_name(self.account_names[index], account) {
                return Some(index);
            }
            index += 1;
        }
        None
    }
}

const fn same_name(left: &str, right: &str) -> bool {
    let (left, right) = (left.as_bytes(), right.as_bytes());
    if left.len() != right.len() {
        return false;
    }
    let mut index = 0;
    while index < left.len() {
        if left[index] != right[index] {
            return false;
        }
        index += 1;
    }
    true
}

const SWAP_ACCOUNTS: &[&str] = &[
    "payer",
    "authority",
    "amm_config",
    "pool_state",
    "input_token_account",
    "output_token_account",
    "input_vault",
    "output_vault",
    "input_token_program",
    "output_token_program",
    "input_token_mint",
    "output_token_mint",
    "observation_state",
    "event_authority",
    "program",
];

/// `collect_creator_quote_fee`: CPI invoked by Markets `collect_pool_rewards`
/// to transfer accrued creator quote fees into `rewards_quote_vault`.
pub const COLLECT_CREATOR_QUOTE_FEE: InstructionLayout = InstructionLayout {
    name: "collect_creator_quote_fee",
    discriminator: [91, 165, 225, 24, 117, 84, 8, 109],
    account_names: &[
        "market_rewards",
        "market",
        "authority",
        "pool_state",
        "amm_config",
        "quote_vault",
        "quote_mint",
        "rewards_quote_vault",
        "token_program",
    ],
};

/// `swap_base_input`: an exact input amount for a minimum output amount.
pub const SWAP_BASE_INPUT: InstructionLayout = InstructionLayout {
    name: "swap_base_input",
    discriminator: [143, 190, 90, 218, 196, 30, 51, 222],
    account_names: SWAP_ACCOUNTS,
};

/// `swap_base_output`: a maximum input amount for an exact output amount.
pub const SWAP_BASE_OUTPUT: InstructionLayout = InstructionLayout {
    name: "swap_base_output",
    discriminator: [55, 217, 98, 86, 163, 74, 180, 173],
    account_names: SWAP_ACCOUNTS,
};

/// Every CP-Swap instruction layout exposed without typed decoding.
pub const INSTRUCTION_LAYOUTS: &[InstructionLayout] =
    &[COLLECT_CREATOR_QUOTE_FEE, SWAP_BASE_INPUT, SWAP_BASE_OUTPUT];
