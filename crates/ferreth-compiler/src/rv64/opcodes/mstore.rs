//! Inline, acyclic lowering of Cancun MSTORE.
use std::fmt::Write;

use super::gas::{emit_static_charge, STATIC_CHARGE_WORDS};
use crate::{
    compiler::symbolic::{ExternalDeclaration, LocalDeclaration, PublisherRole, SymbolicFragment},
    rv64::{
        guest::GUEST_METADATA_AVAILABLE_MEMORY_WORDS_OFFSET,
        memory::{EVM_STACK_SIZE, MAX_AFFORDABLE_MEMORY_WORDS},
        verify::{Fragment, Transfer},
    },
};

pub(crate) fn generate_symbolic_mstore(index: usize, continuation: String) -> SymbolicFragment {
    let entry = format!("guest_mstore_{index}");
    let underflow = format!("{entry}_underflow");
    let range_oog = format!("{entry}_range_oog");
    let capacity = format!("{entry}_capacity");
    let reuse = format!("{entry}_reuse");
    let resource = format!("{entry}_resource");
    let effects = format!("{entry}_effects");
    let retire = format!("{entry}_retire");
    let mut source = format!("{entry}:\n");
    let (gas_check, static_oog) = emit_static_charge(&mut source, &entry, 3);
    writeln!(
        source,
        "    addi t2, s0, 64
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

    // a1 and a2 retain the candidate and current count. a3 holds the delta.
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
    beq a3, zero, {effects}
    sub t0, t0, a3
    sd t0, 32(t1)
{effects}:
    lui t2, {stack_pages}
    add t3, s0, t2
    add t3, t3, a0"
    )
    .unwrap();

    for (group, slot_offset) in [-40, -48, -56, -64].into_iter().enumerate() {
        writeln!(source, "    ld a4, {slot_offset}(s1)").unwrap();
        for byte in 0..8 {
            let shift = 56 - 8 * byte;
            let destination = group * 8 + byte;
            writeln!(
                source,
                "    srli a5, a4, {shift}\n    sb a5, {destination}(t3)"
            )
            .unwrap();
        }
    }
    writeln!(
        source,
        "    beq a1, a2, {retire}
    sd a1, 56(t1)
{retire}:
    addi s1, s1, -64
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
        branch(44, effects, 0, 13, 0),
        branch(118, retire, 0, 11, 12),
    ];
    let mut externals = vec![
        static_oog,
        jump(122, PublisherRole::Underflow),
        jump(123, PublisherRole::OutOfGas),
        jump(124, PublisherRole::Resource),
    ];
    if continuation == PublisherRole::Normal.label() {
        externals.push(jump(121, PublisherRole::Normal));
    } else {
        locals.push(LocalDeclaration {
            site_word: STATIC_CHARGE_WORDS + 121,
            target_symbol: continuation,
            kind: Transfer::Jal { rd: 0 },
        });
    }
    SymbolicFragment::new(source, entry, externals, locals, Fragment::Mstore)
}

pub(super) fn emit_constant(source: &mut String, value: u64, chunks: u32) {
    debug_assert!(value >> (11 * chunks) == 0);
    let first = value >> (11 * (chunks - 1));
    writeln!(source, "    addi t2, zero, {first}").unwrap();
    for chunk in (0..chunks - 1).rev() {
        let digit = (value >> (11 * chunk)) & 2047;
        writeln!(source, "    slli t2, t2, 11\n    addi t2, t2, {digit}").unwrap();
    }
}

pub(super) fn emit_cost(source: &mut String, words: &str, result: &str) {
    writeln!(
        source,
        "    mulhu a5, {words}, {words}
    mul a4, {words}, {words}
    slli a5, a5, 55
    srli a4, a4, 9
    or a4, a4, a5
    slli a6, {words}, 1
    add a6, a6, {words}
    add {result}, a4, a6"
    )
    .unwrap();
}
