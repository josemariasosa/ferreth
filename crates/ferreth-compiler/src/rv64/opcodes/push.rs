use std::fmt::Write;

use crate::{
    compiler::symbolic::{ExternalDeclaration, LocalDeclaration, PublisherRole, SymbolicFragment},
    rv64::verify::{Fragment, Transfer},
};

use super::gas::{emit_static_charge, STATIC_CHARGE_WORDS};

pub(crate) fn generate_symbolic_push1(immediate: u8, index: usize) -> SymbolicFragment {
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
        Fragment::MeteredPush1,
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
