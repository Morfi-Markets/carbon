//! Generated from the frozen Markets IDL; do not modify the contract source.
use carbon_core::borsh;
use solana_pubkey::Pubkey;

#[derive(
    Debug, Clone, borsh::BorshDeserialize, serde::Serialize, serde::Deserialize, PartialEq, Eq, Hash,
)]
pub struct MarketRetiredEvent {
    pub market: Pubkey,
    pub registry_index: u32,
    pub rent_recipient: Pubkey,
    pub rent_refunded_lamports: u64,
    pub ts: i64,
}

impl_carbon_deserialize!(MarketRetiredEvent, "0xe445a52e51cb9a1d2e6b2576fd60c0e9");
