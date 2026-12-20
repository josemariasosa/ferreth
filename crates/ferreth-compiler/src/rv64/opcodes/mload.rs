//! Inline, acyclic lowering of Cancun MLOAD.
use std::fmt::Write;

use super::{
    gas::{emit_static_charge, STATIC_CHARGE_WORDS},
    mstore::{emit_constant, emit_cost},
};
use crate::{
    compiler::symbolic::{ExternalDeclaration, LocalDeclaration, PublisherRole, SymbolicFragment},
    rv64::{
        guest::GUEST_METADATA_AVAILABLE_MEMORY_WORDS_OFFSET,
        memory::{EVM_STACK_SIZE, MAX_AFFORDABLE_MEMORY_WORDS},
        verify::{Fragment, Transfer},
    },
};

pub(crate) fn generate_symbolic_mload(index: usize, continuation: String) -> SymbolicFragment {
    let entry = format!("guest_mload_{index}");
    let underflow = format!("{entry}_underflow");
    let range_oog = format!("{entry}_range_oog");
    let capacity = format!("{entry}_capacity");
    let reuse = format!("{entry}_reuse");
    let resource = format!("{entry}_resource");
    let memory = format!("{entry}_memory");
    let retire = format!("{entry}_retire");
    let mut source = format!("{entry}:\n");
    let (gas_check, static_oog) = emit_static_charge(&mut source, &entry, 3);
    writeln!(
        source,
        "    addi t2, s0, 32
    bltu s1, t2, {underflow}
    ld a4, -24(s1)
    ld a5, -16(s1)
    ld a6, -8(s1)
    or a4, a4, a5
    or a4, a4, a6
    bne a4, zero, {range_oog}
    ld a0, -32(s1)"
    )
    .unwrap();
    emit_constant(&mut source, 32 * MAX_AFFORDABLE_MEMORY_WORDS - 32, 4);
    writeln!(
        source,
        "    bltu t2, a0, {range_oog}
    addi a1, a0, 63
    srli a1, a1, 5
    ld a2, 56(t1)
    addi a3, zero, 0
    bgeu a2, a1, {reuse}"
    )
    .unwrap();

    emit_cost(&mut source, "a1", "a3");
    emit_cost(&mut source, "a2", "a4");
    let available_words_offset = GUEST_METADATA_AVAILABLE_MEMORY_WORDS_OFFSET;
    let stack_pages = EVM_STACK_SIZE >> 12;
    writeln!(
        source,
        "    sub a3, a3, a4
    bltu t0, a3, {range_oog}
    jal zero, {capacity}
{reuse}:
    addi a1, a2, 0
{capacity}:
    ld t2, {available_words_offset}(t1)
    bltu t2, a1, {resource}
    beq a3, zero, {memory}
    sub t0, t0, a3
    sd t0, 32(t1)
{memory}:
    lui t2, {stack_pages}
    add t3, s0, t2
    add t3, t3, a0"
    )
    .unwrap();

    for limb in 0..4 {
        let source_offset = (3 - limb) * 8;
        let destination_offset = -32 + limb * 8;
        writeln!(source, "    addi a5, zero, 0").unwrap();
        for byte in 0..8 {
            let shift = 56 - 8 * byte;
            writeln!(
                source,
                "    lbu a4, {}(t3)\n    slli a4, a4, {shift}\n    or a5, a5, a4",
                source_offset + byte
            )
            .unwrap();
        }
        writeln!(source, "    sd a5, {destination_offset}(s1)").unwrap();
    }
    writeln!(
        source,
        "    beq a1, a2, {retire}
    sd a1, 56(t1)
{retire}:
    jal zero, {continuation}
{underflow}:
    jal zero, {}
{range_oog}:
    jal zero, {}
{resource}:
    jal zero, {}",
        PublisherRole::Underflow.label(),
        PublisherRole::OutOfGas.label(),
        PublisherRole::Resource.label(),
    )
    .unwrap();

    let branch = |site, target_symbol, funct3, rs1, rs2| LocalDeclaration {
        site_word: STATIC_CHARGE_WORDS + site,
        target_symbol,
        kind: Transfer::Branch { funct3, rs1, rs2 },
    };
    let jump = |site, role| ExternalDeclaration {
        site_word: STATIC_CHARGE_WORDS + site,
        role,
        kind: Transfer::Jal { rd: 0 },
    };
    let mut locals = vec![
        gas_check,
        branch(1, underflow, 6, 9, 7),
        branch(7, range_oog.clone(), 1, 14, 0),
        branch(16, range_oog.clone(), 6, 7, 10),
        branch(21, reuse, 7, 12, 11),
        branch(39, range_oog, 6, 5, 13),
        LocalDeclaration {
            site_word: STATIC_CHARGE_WORDS + 40,
            target_symbol: capacity,
            kind: Transfer::Jal { rd: 0 },
        },
        branch(43, resource, 6, 7, 11),
        branch(44, memory, 0, 13, 0),
        branch(154, retire, 0, 11, 12),
    ];
    let mut externals = vec![
        static_oog,
        jump(157, PublisherRole::Underflow),
        jump(158, PublisherRole::OutOfGas),
        jump(159, PublisherRole::Resource),
    ];
    if continuation == PublisherRole::Normal.label() {
        externals.push(jump(156, PublisherRole::Normal));
    } else {
        locals.push(LocalDeclaration {
            site_word: STATIC_CHARGE_WORDS + 156,
            target_symbol: continuation,
            kind: Transfer::Jal { rd: 0 },
        });
    }
    SymbolicFragment::new(source, entry, externals, locals, Fragment::Mload)
}
