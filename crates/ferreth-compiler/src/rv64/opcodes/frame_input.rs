//! Inline, acyclic lowering of Cancun `CALLER` (`0x33`) and `CALLVALUE` (`0x34`).
//!
//! Both opcodes debit 2 static gas before checking stack capacity, then copy
//! their 32-byte host-initialized immutable word from `METADATA_REGION` onto
//! the ascending EVM stack without modifying metadata or EVM memory.

use std::fmt::Write;

use super::gas::{emit_static_charge, STATIC_CHARGE_WORDS};
use crate::{
    compiler::symbolic::{ExternalDeclaration, LocalDeclaration, PublisherRole, SymbolicFragment},
    rv64::{
        guest::{GUEST_METADATA_CALLER_OFFSET, GUEST_METADATA_CALL_VALUE_OFFSET},
        memory::{EVM_STACK_SIZE, EVM_WORD_SIZE},
        verify::{Fragment, Transfer},
    },
};

pub(crate) fn generate_symbolic_caller(index: usize, continuation: String) -> SymbolicFragment {
    generate_symbolic_metadata_word_push(
        format!("guest_caller_{index}"),
        GUEST_METADATA_CALLER_OFFSET,
        continuation,
        Fragment::Caller,
    )
}

pub(crate) fn generate_symbolic_callvalue(index: usize, continuation: String) -> SymbolicFragment {
    generate_symbolic_metadata_word_push(
        format!("guest_callvalue_{index}"),
        GUEST_METADATA_CALL_VALUE_OFFSET,
        continuation,
        Fragment::CallValue,
    )
}

fn generate_symbolic_metadata_word_push(
    entry: String,
    metadata_offset: usize,
    continuation: String,
    fragment: Fragment,
) -> SymbolicFragment {
    let overflow = format!("{entry}_overflow");
    let mut assembly = format!("{entry}:\n");
    // Static charge leaves METADATA_REGION.start() in t1.
    let (gas_check, oog) = emit_static_charge(&mut assembly, &entry, 2);

    let stack_pages = EVM_STACK_SIZE >> 12;
    writeln!(
        assembly,
        "    lui t0, {stack_pages}\n\
         \x20   add t0, s0, t0\n\
         \x20   bgeu s1, t0, {overflow}"
    )
    .unwrap();
    for limb in 0..4 {
        let src = metadata_offset + limb * 8;
        let dst = limb * 8;
        writeln!(assembly, "    ld t0, {src}(t1)\n    sd t0, {dst}(s1)").unwrap();
    }
    writeln!(
        assembly,
        "    addi s1, s1, {EVM_WORD_SIZE}\n\
         \x20   jal zero, {continuation}\n\
         {overflow}:\n\
         \x20   jal zero, {}",
        PublisherRole::Overflow.label()
    )
    .unwrap();

    let mut external_references = vec![
        oog,
        ExternalDeclaration {
            site_word: STATIC_CHARGE_WORDS + 13,
            role: PublisherRole::Overflow,
            kind: Transfer::Jal { rd: 0 },
        },
    ];
    let mut local_transfers = vec![
        gas_check,
        LocalDeclaration {
            site_word: STATIC_CHARGE_WORDS + 2,
            target_symbol: overflow,
            kind: Transfer::Branch {
                funct3: 7,
                rs1: 9,
                rs2: 5,
            },
        },
    ];
    let continuation_site = STATIC_CHARGE_WORDS + 12;
    if continuation == PublisherRole::Normal.label() {
        external_references.push(ExternalDeclaration {
            site_word: continuation_site,
            role: PublisherRole::Normal,
            kind: Transfer::Jal { rd: 0 },
        });
    } else {
        local_transfers.push(LocalDeclaration {
            site_word: continuation_site,
            target_symbol: continuation,
            kind: Transfer::Jal { rd: 0 },
        });
    }

    SymbolicFragment::new(
        assembly,
        entry,
        external_references,
        local_transfers,
        fragment,
    )
}
