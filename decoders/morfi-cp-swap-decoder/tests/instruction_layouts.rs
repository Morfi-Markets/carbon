//! Every CP-Swap instruction layout matches its Anchor `sha256("global:<name>")[..8]`
//! discriminator and supports lookup by name and prefix bytes.

use {
    carbon_morfi_cp_swap_decoder::layout::{
        InstructionLayout, COLLECT_CREATOR_QUOTE_FEE, INSTRUCTION_LAYOUTS, SWAP_BASE_INPUT,
        SWAP_BASE_OUTPUT,
    },
    sha2::{Digest, Sha256},
    std::collections::HashSet,
};

#[test]
fn every_instruction_layout_matches_its_anchor_discriminator() {
    let layouts = [
        ("collect_creator_quote_fee", COLLECT_CREATOR_QUOTE_FEE, 9),
        ("swap_base_input", SWAP_BASE_INPUT, 15),
        ("swap_base_output", SWAP_BASE_OUTPUT, 15),
    ];
    assert_eq!(INSTRUCTION_LAYOUTS.len(), layouts.len());

    let mut names = HashSet::new();
    let mut discriminators = HashSet::new();
    for (name, expected_layout, account_count) in layouts {
        assert!(names.insert(name), "duplicate instruction name {name}");
        assert!(
            discriminators.insert(expected_layout.discriminator),
            "duplicate discriminator for {name}"
        );

        let expected_disc = anchor_ix_discriminator(name);
        assert_eq!(expected_layout.name, name);
        assert_eq!(expected_layout.discriminator, expected_disc, "{name}");
        assert_eq!(expected_layout.account_names.len(), account_count, "{name}");

        let found = InstructionLayout::named(name).expect(name);
        assert_eq!(*found, expected_layout);
        assert_eq!(
            InstructionLayout::for_data(&expected_layout.discriminator),
            Some(found)
        );

        let mut with_args = expected_layout.discriminator.to_vec();
        with_args.extend_from_slice(&[0xaa; 16]);
        assert_eq!(InstructionLayout::for_data(&with_args), Some(found));
    }
}

#[test]
fn instruction_layout_lookup_rejects_short_and_unknown_inputs() {
    let disc = COLLECT_CREATOR_QUOTE_FEE.discriminator;
    for len in 0..8 {
        assert_eq!(InstructionLayout::for_data(&disc[..len]), None);
    }

    let mut unknown = disc;
    unknown[0] ^= 0xff;
    assert_eq!(InstructionLayout::for_data(&unknown), None);
    assert_eq!(InstructionLayout::named("unknown_instruction"), None);
}

#[test]
fn collect_creator_quote_fee_account_positions_match_the_abi() {
    assert_eq!(
        COLLECT_CREATOR_QUOTE_FEE.position("market_rewards"),
        Some(0)
    );
    assert_eq!(COLLECT_CREATOR_QUOTE_FEE.position("market"), Some(1));
    assert_eq!(COLLECT_CREATOR_QUOTE_FEE.position("authority"), Some(2));
    assert_eq!(COLLECT_CREATOR_QUOTE_FEE.position("pool_state"), Some(3));
    assert_eq!(COLLECT_CREATOR_QUOTE_FEE.position("amm_config"), Some(4));
    assert_eq!(COLLECT_CREATOR_QUOTE_FEE.position("quote_vault"), Some(5));
    assert_eq!(COLLECT_CREATOR_QUOTE_FEE.position("quote_mint"), Some(6));
    assert_eq!(
        COLLECT_CREATOR_QUOTE_FEE.position("rewards_quote_vault"),
        Some(7)
    );
    assert_eq!(COLLECT_CREATOR_QUOTE_FEE.position("token_program"), Some(8));
    assert_eq!(COLLECT_CREATOR_QUOTE_FEE.position("payer"), None);
}

fn anchor_ix_discriminator(name: &str) -> [u8; 8] {
    let digest = Sha256::digest(format!("global:{name}"));
    digest[..8].try_into().expect("sha256 digest is 32 bytes")
}
