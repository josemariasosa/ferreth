//! Reusable stack-aware RV64 implementation of EVM `POP`.
//!
//! After charging gas, POP retires one word by updating the next-free stack
//! pointer. An empty stack branches to the shared underflow publisher.

use crate::{
    compiler::symbolic::{ExternalDeclaration, LocalDeclaration, PublisherRole, SymbolicFragment},
    rv64::verify::{Fragment, Transfer},
};
use std::fmt::Write;

use super::gas::{emit_static_charge, STATIC_CHARGE_WORDS};

pub(crate) fn generate_symbolic_pop(index: usize, continuation: String) -> SymbolicFragment {
    let entry = format!("guest_pop_{index}");
    let underflow = format!("pop_underflow_{index}");
    let mut assembly = String::new();
    writeln!(assembly, "{entry}:").unwrap();
    let (gas_check, oog) = emit_static_charge(&mut assembly, &entry, 2);
    writeln!(
        assembly,
        "    bgeu s0, s1, {underflow}\n\
         \x20   addi s1, s1, -32\n\
         \x20   jal zero, {continuation}\n\
         {underflow}:\n\
         \x20   jal zero, {}",
        PublisherRole::Underflow.label()
    )
    .unwrap();

    let mut external_references = vec![
        oog,
        ExternalDeclaration {
            site_word: STATIC_CHARGE_WORDS + 3,
            role: PublisherRole::Underflow,
            kind: Transfer::Jal { rd: 0 },
        },
    ];
    let mut local_references = vec![
        gas_check,
        LocalDeclaration {
            site_word: STATIC_CHARGE_WORDS,
            target_symbol: underflow,
            kind: Transfer::Branch {
                funct3: 7,
                rs1: 8,
                rs2: 9,
            },
        },
    ];
    let continuation_site = STATIC_CHARGE_WORDS + 2;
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
        Fragment::MeteredPop,
    )
}
