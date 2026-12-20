//! Inline, acyclic Cancun RETURN.
use std::fmt::Write;

use super::mstore::{emit_constant, emit_cost};
use crate::{
    compiler::symbolic::{ExternalDeclaration, LocalDeclaration, PublisherRole, SymbolicFragment},
    rv64::{
        guest::GUEST_METADATA_AVAILABLE_MEMORY_WORDS_OFFSET,
        memory::MAX_AFFORDABLE_MEMORY_WORDS,
        verify::{Fragment, Transfer},
    },
};

pub(crate) fn generate_symbolic_return(index: usize) -> SymbolicFragment {
    let entry = format!("guest_return_{index}");
    let mut source = format!(
        "{entry}:\n    addi t2, s0, 64
    bltu s1, t2, {entry}_underflow
    ld a7, -64(s1)
    ld a4, -56(s1)
    ld a5, -48(s1)
    ld a6, -40(s1)
    or a4, a4, a5
    or a4, a4, a6
    bne a4, zero, {entry}_oog
    beq a7, zero, {entry}_empty
    ld a4, -24(s1)
    ld a5, -16(s1)
    ld a6, -8(s1)
    or a4, a4, a5
    or a4, a4, a6
    bne a4, zero, {entry}_oog
    ld a0, -32(s1)\n"
    );
    emit_constant(&mut source, 32 * MAX_AFFORDABLE_MEMORY_WORDS, 4);
    writeln!(
        source,
        "    bltu t2, a7, {entry}_oog
    sub t2, t2, a7
    bltu t2, a0, {entry}_oog
    add a1, a0, a7
    addi a1, a1, 31
    srli a1, a1, 5
    addi t1, s0, -2048
    addi t1, t1, -2048
    ld a2, 56(t1)
    addi a3, zero, 0
    bgeu a2, a1, {entry}_reuse"
    )
    .unwrap();
    emit_cost(&mut source, "a1", "a3");
    emit_cost(&mut source, "a2", "a4");
    let available_words_offset = GUEST_METADATA_AVAILABLE_MEMORY_WORDS_OFFSET;
    writeln!(
        source,
        "    sub a3, a3, a4
    ld t0, 32(t1)
    bltu t0, a3, {entry}_oog
    jal zero, {entry}_capacity
{entry}_reuse:
    addi a1, a2, 0
{entry}_capacity:
    ld t2, {available_words_offset}(t1)
    bltu t2, a1, {entry}_resource
    beq a3, zero, {entry}_retire
    sub t0, t0, a3
    sd t0, 32(t1)
    sd a1, 56(t1)
    jal zero, {entry}_retire
{entry}_empty:
    addi a0, zero, 0
{entry}_retire:
    addi s1, s1, -64
    jal zero, {}
{entry}_underflow:
    jal zero, {}
{entry}_oog:
    jal zero, {}
{entry}_resource:
    jal zero, {}",
        PublisherRole::Return.label(),
        PublisherRole::Underflow.label(),
        PublisherRole::OutOfGas.label(),
        PublisherRole::Resource.label(),
    )
    .unwrap();

    let local = |site_word, suffix, kind| LocalDeclaration {
        site_word,
        target_symbol: format!("{entry}_{suffix}"),
        kind,
    };
    let branch =
        |site, suffix, funct3, rs1, rs2| local(site, suffix, Transfer::Branch { funct3, rs1, rs2 });
    let jump = Transfer::Jal { rd: 0 };
    let locals = vec![
        branch(1, "underflow", 6, 9, 7),
        branch(8, "oog", 1, 14, 0),
        branch(9, "empty", 0, 17, 0),
        branch(15, "oog", 1, 14, 0),
        branch(24, "oog", 6, 7, 17),
        branch(26, "oog", 6, 7, 10),
        branch(34, "reuse", 7, 12, 11),
        branch(53, "oog", 6, 5, 13),
        local(54, "capacity", jump),
        branch(57, "resource", 6, 7, 11),
        branch(58, "retire", 0, 13, 0),
        local(62, "retire", jump),
    ];
    let externals = [
        (65, PublisherRole::Return),
        (66, PublisherRole::Underflow),
        (67, PublisherRole::OutOfGas),
        (68, PublisherRole::Resource),
    ]
    .into_iter()
    .map(|(site_word, role)| ExternalDeclaration {
        site_word,
        role,
        kind: jump,
    })
    .collect();
    SymbolicFragment::new(source, entry, externals, locals, Fragment::Return)
}
