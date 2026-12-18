//! Stack-aware RV64 implementation of EVM SWAP1–SWAP16.

use std::fmt::Write;

use crate::{
    compiler::symbolic::{ExternalDeclaration, LocalDeclaration, PublisherRole, SymbolicFragment},
    rv64::verify::{Fragment, Transfer},
};

use super::gas::{emit_static_charge, STATIC_CHARGE_WORDS};

pub(crate) fn generate_symbolic_swap(
    index: usize,
    distance: u8,
    continuation: String,
) -> SymbolicFragment {
    assert!((1..=16).contains(&distance));
    let entry = format!("guest_swap{distance}_{index}");
    let underflow = format!("swap{distance}_underflow_{index}");
    let mut assembly = String::new();
    writeln!(assembly, "{entry}:").unwrap();
    let (gas_check, oog) = emit_static_charge(&mut assembly, &entry, 3);
    let required = 32 * (i32::from(distance) + 1);
    writeln!(
        assembly,
        "    addi t0, s0, {required}\n    bltu s1, t0, {underflow}"
    )
    .unwrap();
    for limb in [0, 8, 16, 24] {
        let top = limb - 32;
        let other = limb - required;
        writeln!(
            assembly,
            "    ld t1, {top}(s1)\n    ld t2, {other}(s1)\n    sd t2, {top}(s1)\n    sd t1, {other}(s1)"
        )
        .unwrap();
    }
    writeln!(
        assembly,
        "    jal zero, {continuation}\n{underflow}:\n    jal zero, {}",
        PublisherRole::Underflow.label()
    )
    .unwrap();

    let mut external_references = vec![
        oog,
        ExternalDeclaration {
            site_word: STATIC_CHARGE_WORDS + 19,
            role: PublisherRole::Underflow,
            kind: Transfer::Jal { rd: 0 },
        },
    ];
    let mut local_references = vec![
        gas_check,
        LocalDeclaration {
            site_word: STATIC_CHARGE_WORDS + 1,
            target_symbol: underflow,
            kind: Transfer::Branch {
                funct3: 6,
                rs1: 9,
                rs2: 5,
            },
        },
    ];
    let continuation_site = STATIC_CHARGE_WORDS + 18;
    if continuation == PublisherRole::Normal.label() {
        external_references.push(ExternalDeclaration {
            site_word: continuation_site,
            role: PublisherRole::Normal,
            kind: Transfer::Jal { rd: 0 },
        });
    } else {
        local_references.push(LocalDeclaration {
            site_word: continuation_site,
            target_symbol: continuation,
            kind: Transfer::Jal { rd: 0 },
        });
    }
    SymbolicFragment::new(
        assembly,
        entry,
        external_references,
        local_references,
        Fragment::MeteredSwap(distance),
    )
}
