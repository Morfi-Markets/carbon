# carbon-morfi-cp-swap-decoder

Partial Morfi CP-Swap compatibility decoder and ABI types for Carbon 2.
Extracted from Morfi monorepo `ef225925c085ed1d0b5c31063b695729767a473c`.

```rust
use carbon_morfi_cp_swap_decoder::MorfiCpSwapDecoder;

let decoder = MorfiCpSwapDecoder::default();
// For another deployment, pass its address to MorfiCpSwapDecoder::new(program_id).
```

The decoder owns byte layouts, discriminators, and positional account arrangement.
It has no dependency on the Morfi indexer, database, environment, or contracts.
The public tuple-variant enum deliberately preserves the existing Morfi API instead
of adopting Carbon 2's generated struct-variant schema. Serde remains enabled.

The decoder accepts only its configured program ID. Unknown or malformed data
returns `None`. Borsh layouts permit trailing bytes. Account arrangement checks the
required positional prefix; it does not verify signer or writable privileges.

This PR makes decoders available in the Morfi public fork. It does not switch
the indexer to these crates or change deployed behavior. The legacy generator is
not included; the ABI source is pinned rather than regenerated.

Supported instructions are `CreateAmmConfig`, `UpdateAmmConfig`, and
`UpdatePoolStatus`, plus `LpChange` and `Swap` CPI events. `AmmConfig` supports
`CarbonDeserialize` byte decoding; an `AccountDecoder` is not implemented. This
crate is not a complete generated IDL package.

`layout::COLLECT_CREATOR_QUOTE_FEE`, `layout::SWAP_BASE_INPUT`, and
`layout::SWAP_BASE_OUTPUT` give the discriminators and ordered account names of
those CP-Swap instructions without typed decoding, collected in
`layout::INSTRUCTION_LAYOUTS` with `InstructionLayout::named` and
`InstructionLayout::for_data`.

`layout::account_discriminators` gives the 8-byte Anchor discriminator constant of
each CP-Swap program account (`AMM_CONFIG`, `OBSERVATION_STATE`, `POOL_STATE`).
`layout::ACCOUNT_LAYOUTS` lists them with their ABI names, with lookup helpers on
`layout::AccountLayout`. `accounts::AmmConfig::DISCRIMINATOR` exposes `[u8; 8]`
from the same constant.

`seeds` gives the first seed of each CP-Swap PDA, for example `seeds::AMM_CONFIG`.
`seeds::ALL` lists them.

The `layout` and `seeds` modules have no dependencies. Set
`default-features = false` to build only them. The default `decoder` feature adds
Carbon decoding, the ABI types, and their Solana dependencies.

The swap layout includes trade, protocol, fund, and creator fee fields, fee-side
flags, and token owners. Short historical swap layouts are rejected.
No new logging is added to this existing decoding flow.
