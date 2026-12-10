use std::fmt::Write;

use alloy_primitives::U256;

use crate::{
    compiler::symbolic::{ExternalDeclaration, LocalDeclaration, PublisherRole, SymbolicFragment},
    rv64::{
        memory::{EVM_STACK_SIZE, EVM_WORD_SIZE},
        verify::{Fragment, Transfer},
    },
};

use super::gas::{emit_static_charge, STATIC_CHARGE_WORDS};

pub(crate) fn generate_symbolic_push1(
    immediate: u8,
    expected: u8,
    index: usize,
) -> SymbolicFragment {
    let entry = format!("guest_push1_{index}");
    let overflow = format!("push1_overflow_{index}");
    let continuation = format!("push1_continue_{index}");
    let mut assembly = String::new();
    writeln!(assembly, "{entry}:").unwrap();
    let (gas_check, oog) = emit_static_charge(&mut assembly, &entry, 3);
    emit_push1_body(&mut assembly, immediate, &overflow, &continuation);
    writeln!(
        &mut assembly,
        "{overflow}:\n    jal zero, {}\n{continuation}:",
        PublisherRole::Overflow.label()
    )
    .unwrap();
    SymbolicFragment::new(
        assembly,
        entry,
        vec![
            ExternalDeclaration {
                site_word: STATIC_CHARGE_WORDS + 10,
                role: PublisherRole::Overflow,
                kind: Transfer::Jal { rd: 0 },
            },
            oog,
        ],
        vec![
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
            LocalDeclaration {
                site_word: STATIC_CHARGE_WORDS + 9,
                target_symbol: continuation,
                kind: Transfer::Jal { rd: 0 },
            },
        ],
        Fragment::MeteredPush1(expected),
    )
}

fn emit_push1_body(assembly: &mut String, immediate: u8, overflow: &str, continuation: &str) {
    // Deriving the limit from s0 avoids materializing the 0x8010_9000 guest
    // address, whose 32-bit sign extension is inconvenient on RV64.
    writeln!(
        assembly,
        "    lui t0, 8\n\
             \x20   add t0, s0, t0\n\
             \x20   bgeu s1, t0, {overflow}\n\
             \x20   addi t0, zero, {immediate}\n\
             \x20   sd t0, 0(s1)\n\
             \x20   sd zero, 8(s1)\n\
             \x20   sd zero, 16(s1)\n\
             \x20   sd zero, 24(s1)\n\
             \x20   addi s1, s1, 32\n\
             \x20   jal zero, {continuation}"
    )
    .unwrap();
}

pub(crate) fn emit_symbolic_wide_push(
    value: U256,
    entry: &str,
    continuation: &str,
) -> (String, Vec<ExternalDeclaration>, Vec<LocalDeclaration>) {
    let overflow = format!("{entry}_overflow");
    let mut assembly = format!("{entry}:\n");
    let (gas_check, oog) = emit_static_charge(&mut assembly, entry, 3);
    let stack_pages = EVM_STACK_SIZE >> 12;
    writeln!(
        assembly,
        "    lui t0, {stack_pages}\n    add t0, s0, t0\n    bgeu s1, t0, {overflow}"
    )
    .unwrap();
    for (index, &limb) in value.as_limbs().iter().enumerate() {
        writeln!(assembly, "    addi t0, zero, {}", limb >> 55).unwrap();
        for shift in [44, 33, 22, 11, 0] {
            let chunk = (limb >> shift) & 0x7ff;
            writeln!(assembly, "    slli t0, t0, 11\n    addi t0, t0, {chunk}").unwrap();
        }
        writeln!(assembly, "    sd t0, {}(s1)", index * 8).unwrap();
    }
    writeln!(
        assembly,
        "    addi s1, s1, {EVM_WORD_SIZE}\n    jal zero, {continuation}\n\
         {overflow}:\n    jal zero, {}",
        PublisherRole::Overflow.label()
    )
    .unwrap();

    (
        assembly,
        vec![
            oog,
            ExternalDeclaration {
                site_word: 61,
                role: PublisherRole::Overflow,
                kind: Transfer::Jal { rd: 0 },
            },
        ],
        vec![
            gas_check,
            LocalDeclaration {
                site_word: 10,
                target_symbol: overflow,
                kind: Transfer::Branch {
                    funct3: 7,
                    rs1: 9,
                    rs2: 5,
                },
            },
            LocalDeclaration {
                site_word: 60,
                target_symbol: continuation.to_owned(),
                kind: Transfer::Jal { rd: 0 },
            },
        ],
    )
}
