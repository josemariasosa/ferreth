//! Fixed-cost, occurrence-local U256 comparisons and bitwise operations.

use std::fmt::Write;

use crate::{
    compiler::symbolic::{ExternalDeclaration, LocalDeclaration, PublisherRole, SymbolicFragment},
    rv64::verify::{Fragment, Transfer},
    WordOp,
};

use super::gas::{emit_static_charge, STATIC_CHARGE_WORDS};

pub(crate) fn generate_symbolic_word(
    index: usize,
    op: WordOp,
    continuation: String,
) -> SymbolicFragment {
    let entry = format!("guest_word_{index}");
    let underflow = format!("{entry}_underflow");
    let write_result = format!("{entry}_write");
    let mut source = format!("{entry}:\n");
    let (gas_check, oog) = emit_static_charge(&mut source, &entry, 3);
    let unary = matches!(op, WordOp::Iszero | WordOp::Not);
    let destination = if unary { -32 } else { -64 };
    let (guard_words, guard) = if unary {
        writeln!(source, "    bgeu s0, s1, {underflow}").unwrap();
        (
            1,
            Transfer::Branch {
                funct3: 7,
                rs1: 8,
                rs2: 9,
            },
        )
    } else {
        writeln!(source, "    addi t0, s0, 64\n    bltu s1, t0, {underflow}").unwrap();
        (
            2,
            Transfer::Branch {
                funct3: 6,
                rs1: 9,
                rs2: 5,
            },
        )
    };
    let mut locals = vec![
        gas_check,
        LocalDeclaration {
            site_word: STATIC_CHARGE_WORDS + guard_words - 1,
            target_symbol: underflow.clone(),
            kind: guard,
        },
    ];
    let start = STATIC_CHARGE_WORDS + guard_words;
    let operation_words = match op {
        WordOp::Lt | WordOp::Gt | WordOp::Slt => {
            for (position, offset) in [24, 16, 8, 0].into_iter().enumerate() {
                let compare = if op == WordOp::Slt && offset == 24 {
                    "slt"
                } else {
                    "sltu"
                };
                let (left, right) = if op == WordOp::Gt {
                    ("t1", "t0")
                } else {
                    ("t0", "t1")
                };
                writeln!(
                    source,
                    "    ld t0, {}(s1)\n    ld t1, {}(s1)\n    {compare} t2, {left}, {right}",
                    -32 + offset,
                    -64 + offset
                )
                .unwrap();
                if offset != 0 {
                    writeln!(source, "    bne t0, t1, {write_result}").unwrap();
                    locals.push(LocalDeclaration {
                        site_word: start + position as u64 * 4 + 3,
                        target_symbol: write_result.clone(),
                        kind: Transfer::Branch {
                            funct3: 1,
                            rs1: 5,
                            rs2: 6,
                        },
                    });
                }
            }
            writeln!(source, "{write_result}:").unwrap();
            15
        }
        WordOp::Eq | WordOp::Iszero => {
            writeln!(source, "    addi t2, zero, 0").unwrap();
            for offset in [0, 8, 16, 24] {
                writeln!(source, "    ld t0, {}(s1)", -32 + offset).unwrap();
                if op == WordOp::Eq {
                    writeln!(
                        source,
                        "    ld t1, {}(s1)\n    xor t0, t0, t1",
                        -64 + offset
                    )
                    .unwrap();
                }
                writeln!(source, "    or t2, t2, t0").unwrap();
            }
            writeln!(source, "    sltiu t2, t2, 1").unwrap();
            if unary {
                10
            } else {
                18
            }
        }
        WordOp::And | WordOp::Or | WordOp::Not => {
            for offset in [0, 8, 16, 24] {
                writeln!(source, "    ld t0, {}(s1)", -32 + offset).unwrap();
                match op {
                    WordOp::Not => writeln!(source, "    xori t0, t0, -1").unwrap(),
                    WordOp::And | WordOp::Or => {
                        let mnemonic = if op == WordOp::And { "and" } else { "or" };
                        writeln!(
                            source,
                            "    ld t1, {}(s1)\n    {mnemonic} t0, t0, t1",
                            -64 + offset
                        )
                        .unwrap();
                    }
                    _ => unreachable!(),
                }
                writeln!(source, "    sd t0, {}(s1)", destination + offset).unwrap();
            }
            if unary {
                12
            } else {
                16
            }
        }
    };
    let boolean = matches!(
        op,
        WordOp::Lt | WordOp::Gt | WordOp::Slt | WordOp::Eq | WordOp::Iszero
    );
    if boolean {
        writeln!(source, "    sd t2, {destination}(s1)").unwrap();
        for offset in [8, 16, 24] {
            writeln!(source, "    sd zero, {}(s1)", destination + offset).unwrap();
        }
    }
    if !unary {
        writeln!(source, "    addi s1, s1, -32").unwrap();
    }
    let continuation_site = start + operation_words + 4 * u64::from(boolean) + u64::from(!unary);
    writeln!(
        source,
        "    jal zero, {continuation}\n{underflow}:\n    jal zero, {}",
        PublisherRole::Underflow.label()
    )
    .unwrap();
    let mut externals = vec![
        oog,
        ExternalDeclaration {
            site_word: continuation_site + 1,
            role: PublisherRole::Underflow,
            kind: Transfer::Jal { rd: 0 },
        },
    ];
    if continuation == PublisherRole::Normal.label() {
        externals.push(ExternalDeclaration {
            site_word: continuation_site,
            role: PublisherRole::Normal,
            kind: Transfer::Jal { rd: 0 },
        });
    } else {
        locals.push(LocalDeclaration {
            site_word: continuation_site,
            target_symbol: continuation,
            kind: Transfer::Jal { rd: 0 },
        });
    }
    SymbolicFragment::new(source, entry, externals, locals, Fragment::MeteredWord(op))
}
