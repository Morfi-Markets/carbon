//! Anchor discriminators of the current Markets program accounts.

/// `AdminConfig` account discriminator.
pub const ADMIN_CONFIG: [u8; 8] = [156, 10, 79, 161, 71, 9, 62, 77];
/// `ConvictionMarketConfig` account discriminator.
pub const CONVICTION_MARKET_CONFIG: [u8; 8] = [222, 228, 85, 49, 172, 146, 18, 25];
/// `EventSchedule` account discriminator.
pub const EVENT_SCHEDULE: [u8; 8] = [169, 215, 68, 112, 0, 24, 80, 59];
/// `Gift` account discriminator.
pub const GIFT: [u8; 8] = [228, 29, 11, 4, 86, 244, 244, 33];
/// `GiftConfig` account discriminator.
pub const GIFT_CONFIG: [u8; 8] = [30, 120, 111, 208, 222, 196, 72, 201];
/// `Market` account discriminator.
pub const MARKET: [u8; 8] = [219, 190, 213, 55, 0, 227, 198, 154];
/// `MarketRegistry` account discriminator (omitted from the Anchor IDL because
/// instructions pass it as `UncheckedAccount`).
pub const MARKET_REGISTRY: [u8; 8] = [200, 118, 217, 126, 179, 169, 172, 104];
/// `MarketRewards` account discriminator.
pub const MARKET_REWARDS: [u8; 8] = [34, 139, 110, 190, 114, 130, 235, 36];
/// `MarketTombstone` account discriminator written in place by `retire_market`
/// (omitted from the Anchor IDL).
pub const MARKET_TOMBSTONE: [u8; 8] = [73, 197, 115, 18, 66, 80, 41, 116];
/// `StockAllocation` account discriminator.
pub const STOCK_ALLOCATION: [u8; 8] = [152, 25, 251, 70, 30, 157, 237, 10];
/// `TimedMarketConfig` account discriminator.
pub const TIMED_MARKET_CONFIG: [u8; 8] = [124, 223, 37, 0, 23, 235, 160, 189];
/// `UserPositions` account discriminator.
pub const USER_POSITIONS: [u8; 8] = [97, 163, 100, 87, 105, 248, 138, 152];
