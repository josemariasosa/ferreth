//! Inline, acyclic lowering of Cancun frame-input opcodes:
//! `CALLER` (`0x33`), `CALLVALUE` (`0x34`), `CALLDATALOAD` (`0x35`), and
//! `CALLDATASIZE` (`0x36`).
//!
//! All four opcodes charge their static Cancun gas before validating stack
//! preconditions, read only host-initialized immutable metadata and bounded
//! high-end calldata, and never modify metadata or expand EVM linear memory.

use std::fmt::Write;

use super::gas::{emit_static_charge, STATIC_CHARGE_WORDS};
use crate::{
    compiler::symbolic::{ExternalDeclaration, LocalDeclaration, PublisherRole, SymbolicFragment},
    rv64::{
        guest::{
            GUEST_METADATA_CALLDATA_BASE_OFFSET, GUEST_METADATA_CALLDATA_LEN_OFFSET,
            GUEST_METADATA_CALLER_OFFSET, GUEST_METADATA_CALL_VALUE_OFFSET,
        },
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

pub(crate) fn generate_symbolic_calldatasize(
    index: usize,
    continuation: String,
) -> SymbolicFragment {
    let entry = format!("guest_calldatasize_{index}");
    let overflow = format!("{entry}_overflow");
    let mut assembly = format!("{entry}:\n");
    // Static charge leaves METADATA_REGION.start() in t1.
    let (gas_check, oog) = emit_static_charge(&mut assembly, &entry, 2);

    let stack_pages = EVM_STACK_SIZE >> 12;
    let len_offset = GUEST_METADATA_CALLDATA_LEN_OFFSET;
    writeln!(
        assembly,
        "    lui t0, {stack_pages}\n\
         \x20   add t0, s0, t0\n\
         \x20   bgeu s1, t0, {overflow}\n\
         \x20   ld t0, {len_offset}(t1)\n\
         \x20   sd t0, 0(s1)\n\
         \x20   sd zero, 8(s1)\n\
         \x20   sd zero, 16(s1)\n\
         \x20   sd zero, 24(s1)\n\
         \x20   addi s1, s1, {EVM_WORD_SIZE}\n\
         \x20   jal zero, {continuation}\n\
         {overflow}:\n\
         \x20   jal zero, {}",
        PublisherRole::Overflow.label()
    )
    .unwrap();

    let mut external_references = vec![
        oog,
        ExternalDeclaration {
            site_word: STATIC_CHARGE_WORDS + 10,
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
    let continuation_site = STATIC_CHARGE_WORDS + 9;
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
        Fragment::CallDataSize,
    )
}

pub(crate) fn generate_symbolic_calldataload(
    index: usize,
    continuation: String,
) -> SymbolicFragment {
    let entry = format!("guest_calldataload_{index}");
    let underflow = format!("{entry}_underflow");
    let zero_word = format!("{entry}_zero_word");
    let mut assembly = format!("{entry}:\n");
    // Static charge (3 gas) leaves METADATA_REGION.start() in t1.
    let (gas_check, oog) = emit_static_charge(&mut assembly, &entry, 3);

    let len_offset = GUEST_METADATA_CALLDATA_LEN_OFFSET;
    let base_offset = GUEST_METADATA_CALLDATA_BASE_OFFSET;
    writeln!(
        assembly,
        "    addi t2, s0, 32\n\
         \x20   bltu s1, t2, {underflow}\n\
         \x20   ld a4, -24(s1)\n\
         \x20   ld a5, -16(s1)\n\
         \x20   ld a6, -8(s1)\n\
         \x20   or a4, a4, a5\n\
         \x20   or a4, a4, a6\n\
         \x20   bne a4, zero, {zero_word}\n\
         \x20   ld a0, -32(s1)\n\
         \x20   ld a1, {len_offset}(t1)\n\
         \x20   bgeu a0, a1, {zero_word}\n\
         \x20   sub a2, a1, a0\n\
         \x20   ld t3, {base_offset}(t1)\n\
         \x20   add t3, t3, a0"
    )
    .unwrap();

    let mut local_transfers = vec![
        gas_check,
        LocalDeclaration {
            site_word: STATIC_CHARGE_WORDS + 1,
            target_symbol: underflow.clone(),
            kind: Transfer::Branch {
                funct3: 6,
                rs1: 9,
                rs2: 7,
            },
        },
        LocalDeclaration {
            site_word: STATIC_CHARGE_WORDS + 7,
            target_symbol: zero_word.clone(),
            kind: Transfer::Branch {
                funct3: 1,
                rs1: 14,
                rs2: 0,
            },
        },
        LocalDeclaration {
            site_word: STATIC_CHARGE_WORDS + 10,
            target_symbol: zero_word.clone(),
            kind: Transfer::Branch {
                funct3: 7,
                rs1: 10,
                rs2: 11,
            },
        },
    ];

    for limb in 0..4usize {
        let limb_base = 14u64 + (limb as u64) * 42;
        let source_offset = (3 - limb) * 8;
        let destination_offset = -32 + (limb as i32) * 8;
        let store_label = format!("{entry}_limb_{limb}_store");
        writeln!(assembly, "    addi a5, zero, 0").unwrap();
        for byte in 0..8usize {
            let byte_index = source_offset + byte;
            let shift = 56 - 8 * byte;
            let guard_site = limb_base + 1 + (byte as u64) * 5 + 1;
            writeln!(
                assembly,
                "    addi t2, zero, {byte_index}\n\
                 \x20   bgeu t2, a2, {store_label}\n\
                 \x20   lbu a4, {byte_index}(t3)\n\
                 \x20   slli a4, a4, {shift}\n\
                 \x20   or a5, a5, a4"
            )
            .unwrap();
            local_transfers.push(LocalDeclaration {
                site_word: STATIC_CHARGE_WORDS + guard_site,
                target_symbol: store_label.clone(),
                kind: Transfer::Branch {
                    funct3: 7,
                    rs1: 7,
                    rs2: 12,
                },
            });
        }
        writeln!(
            assembly,
            "{store_label}:\n\
             \x20   sd a5, {destination_offset}(s1)"
        )
        .unwrap();
    }

    writeln!(
        assembly,
        "    jal zero, {continuation}\n\
         {zero_word}:\n\
         \x20   sd zero, -32(s1)\n\
         \x20   sd zero, -24(s1)\n\
         \x20   sd zero, -16(s1)\n\
         \x20   sd zero, -8(s1)\n\
         \x20   jal zero, {continuation}\n\
         {underflow}:\n\
         \x20   jal zero, {}",
        PublisherRole::Underflow.label()
    )
    .unwrap();

    let mut external_references = vec![
        oog,
        ExternalDeclaration {
            site_word: STATIC_CHARGE_WORDS + 188,
            role: PublisherRole::Underflow,
            kind: Transfer::Jal { rd: 0 },
        },
    ];
    for continuation_site in [STATIC_CHARGE_WORDS + 182, STATIC_CHARGE_WORDS + 187] {
        if continuation == PublisherRole::Normal.label() {
            external_references.push(ExternalDeclaration {
                site_word: continuation_site,
                role: PublisherRole::Normal,
                kind: Transfer::Jal { rd: 0 },
            });
        } else {
            local_transfers.push(LocalDeclaration {
                site_word: continuation_site,
                target_symbol: continuation.clone(),
                kind: Transfer::Jal { rd: 0 },
            });
        }
    }

    SymbolicFragment::new(
        assembly,
        entry,
        external_references,
        local_transfers,
        Fragment::CallDataLoad,
    )
}
