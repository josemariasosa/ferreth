//! Reusable stack-aware RV64 implementation of EVM `DUP1`.
//!
//! After charging gas, DUP1 checks for underflow and overflow before copying
//! the top U256 word to the next-free slot and advancing `s1`.

use crate::{
    compiler::symbolic::{ExternalDeclaration, LocalDeclaration, PublisherRole, SymbolicFragment},
    rv64::verify::{Fragment, Transfer},
};
use std::fmt::Write;

use super::gas::{emit_static_charge, STATIC_CHARGE_WORDS};

pub(crate) fn generate_symbolic_dup1(index: usize, continuation: String) -> SymbolicFragment {
    let entry = format!("guest_dup1_{index}");
    let underflow = format!("dup1_underflow_{index}");
    let overflow = format!("dup1_overflow_{index}");
    let mut assembly = String::new();
    writeln!(assembly, "{entry}:").unwrap();
    let (gas_check, oog) = emit_static_charge(&mut assembly, &entry, 3);
    writeln!(
        assembly,
        "    bgeu s0, s1, {underflow}\n\
         \x20   lui t0, 8\n\
         \x20   add t0, s0, t0\n\
         \x20   bgeu s1, t0, {overflow}\n\
         \x20   ld t1, -32(s1)\n\
         \x20   ld t2, -24(s1)\n\
         \x20   ld t3, -16(s1)\n\
         \x20   ld t4, -8(s1)\n\
         \x20   sd t1, 0(s1)\n\
         \x20   sd t2, 8(s1)\n\
         \x20   sd t3, 16(s1)\n\
         \x20   sd t4, 24(s1)\n\
         \x20   addi s1, s1, 32\n\
         \x20   jal zero, {continuation}\n\
         {underflow}:\n\
         \x20   jal zero, {}\n\
         {overflow}:\n\
         \x20   jal zero, {}",
        PublisherRole::Underflow.label(),
        PublisherRole::Overflow.label()
    )
    .unwrap();

    let mut external_references = vec![
        oog,
        ExternalDeclaration {
            site_word: STATIC_CHARGE_WORDS + 14,
            role: PublisherRole::Underflow,
            kind: Transfer::Jal { rd: 0 },
        },
        ExternalDeclaration {
            site_word: STATIC_CHARGE_WORDS + 15,
            role: PublisherRole::Overflow,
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
        LocalDeclaration {
            site_word: STATIC_CHARGE_WORDS + 3,
            target_symbol: overflow,
            kind: Transfer::Branch {
                funct3: 7,
                rs1: 9,
                rs2: 5,
            },
        },
    ];
    let continuation_site = STATIC_CHARGE_WORDS + 13;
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
        Fragment::MeteredDup1,
    )
}
