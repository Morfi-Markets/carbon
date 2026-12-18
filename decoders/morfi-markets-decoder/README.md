# carbon-morfi-markets-decoder

Partial Morfi Markets compatibility decoder and ABI types for Carbon 2.
Extracted from Morfi monorepo `ef225925c085ed1d0b5c31063b695729767a473c`.

```rust
use carbon_morfi_markets_decoder::MorfiMarketsDecoder;

let decoder = MorfiMarketsDecoder::default();
// For another deployment, pass its address to MorfiMarketsDecoder::new(program_id).
```

The decoder owns byte layouts, discriminators, and positional account arrangement.
It has no dependency on the Morfi indexer, database, environment, or contracts.
The public tuple-variant enum deliberately preserves the existing Morfi API instead
of adopting Carbon 2's generated struct-variant schema. Serde remains enabled.

The decoder accepts only its configured program ID. Unknown discriminators and
malformed supported event payloads return `None`. A payload with a current event
discriminator that the current layout rejects also returns `None`: it is never
tried against a legacy layout. `TradeEvent`, `MarketFundingCompleted`, and
`MarketBoostedEvent` share their discriminators with legacy events of the same
name, so a fall-through would turn a malformed current event into a legacy one.
Legacy `TradeEvent` history emitted by the same program ID cannot be replayed
through this decoder, because the current layout reads each such body and either
rejects it or, when the overlapping bytes happen to fit, misreads it as a current
`TradeEvent`; current deployments use a fresh program ID.
Recognized current instruction contexts retain their raw bytes without validating
arguments or account presence.
The typed configuration initializers require the exact size. Other instruction
and event layouts permit trailing bytes. Account arrangement is separate from
decoding and does not verify signer or writable privileges.

Use `current::CurrentInstruction` for recognized current instructions and
`current::CurrentEvent` for current typed CPI events. Current instruction account
mapping accepts the required prefix plus extra accounts; argument bytes remain raw.

Use `CarbonDeserialize::deserialize` with `current::AdminConfig`,
`current::ConvictionMarketConfig`, or `current::TimedMarketConfig` to decode stored
account data. Each decoder requires its discriminator and the exact Borsh body.
The caller verifies the owner, executable flag, and PDA.

`layout::InstructionLayout` gives the name, discriminator, and ordered account
names of a current instruction without instruction data. Find a layout with
`InstructionLayout::named` or `InstructionLayout::for_data`, or read every layout
in `layout::INSTRUCTION_LAYOUTS`. `CurrentInstruction::decode` uses the same table,
and `current` re-exports both items. `InstructionLayout::position` is a `const fn`.

Call `CurrentInstruction::config_args()` on a recognized instruction to read the
arguments of admin and gift config initializers and config policy changes. The
method returns `instructions::ConfigInstructionArgs` for a valid input. The
conviction and timed preset initializers have separate types in `instructions`.

`layout::EVENT_LAYOUTS` gives the name and discriminator of each current CPI event,
one for each `CurrentEvent` variant. An event payload starts with
`layout::ANCHOR_EVENT_TAG` and then the discriminator. `CurrentEvent::recognizes`
uses the same table.

`layout::account_discriminators` gives the 8-byte Anchor discriminator constant of
each current program account, for example `layout::account_discriminators::MARKET`,
`layout::account_discriminators::EVENT_SCHEDULE`, and
`layout::account_discriminators::MARKET_REGISTRY` (including `MarketRegistry` and
`MarketTombstone`, which Anchor's IDL omits because instructions pass them as
`UncheckedAccount`). `layout::ACCOUNT_LAYOUTS` lists them with their ABI names,
with lookup helpers on `layout::AccountLayout`. The decoded config account types
(`AdminConfig`, `GiftConfig`, `ConvictionMarketConfig`, `TimedMarketConfig`) reuse
these constants for their `DISCRIMINATOR`.

`seeds` gives the first seed of each Markets PDA, for example
`seeds::USER_POSITIONS`. Each constant's documentation gives the other seeds in
order. `seeds::ALL` lists them.

The `layout` and `seeds` modules have no dependencies. Set
`default-features = false` to build only them. The default `decoder` feature adds
Carbon decoding, the ABI types, and their Solana dependencies.

`AddOutcome`, `CreateMarket`, `CreateTimedMarket`, and `PrepareOutcomes` under
`instructions` preserve earlier typed layouts. Do not use their account helpers on
current instructions: account counts and positions differ. `Back` is the exception:
its account arrangement follows the current sponsored `back` order, with `payer`,
`transaction_authority`, `user_positions`, and `system_program`. Some share current
instruction discriminators, so the main decoder returns `CurrentInstruction`
before considering legacy typed variants. Legacy `AddOutcome` arrangement requires
exactly five accounts rather than accepting an arbitrary suffix.

Typed configuration and schedule support is also retained through
`InitConvictionMarketConfig`, `InitTimedMarketConfig`, `InitEventSchedule`, and
`UpdateTimedMarketSchedule`. This crate is not a complete generated IDL package.

This PR makes decoders available in the Morfi public fork. It does not switch
the indexer to these crates or change deployed behavior. The legacy generator is
not included; the ABI source is pinned rather than regenerated.

`CurrentInstruction` recognizes an instruction discriminator and retains its raw
bytes and positional account names. It does not validate instruction arguments.
`CurrentEvent::recognizes` distinguishes known discriminators from unknown data,
including recognized but truncated events. CPI events use the 8-byte Anchor
self-CPI tag followed by the 8-byte event discriminator.

`markets.undecodable_event` reports undecodable emitted events, with the
discriminator, the current event name (`unknown` when the discriminator is not a
current event), and the payload length. A valid `SellCapApplied` is intentionally
omitted without a warning; malformed payloads remain reported. Logging is
performed once by the decoder, through `log`.

Storage-specific JSON conversion, signed `i64` amount validation, accounting wallet
selection, and transaction locking stay in the indexer. Current events have no
`u128` field, so no wide-integer string serializer is needed.

`TradeEvent` ends with `callout_code: Option<[u8; 8]>`. Events emitted before the
Markets callout upgrade end before this field; they decode with `None`. JSON omits
the field when it is `None`.

See [verification](VERIFICATION.md) and fixture provenance under `tests/fixtures`.

For the preserved legacy creation layouts on custom deployments, call
`CreateMarket::arrange_accounts_for_program` or
`CreateTimedMarket::arrange_accounts_for_program` with the configured program ID.
Their `ArrangeAccounts` trait implementations use the default devnet program ID
for the optional schedule sentinel. The account list's program slot is not trusted
to select the deployment.
