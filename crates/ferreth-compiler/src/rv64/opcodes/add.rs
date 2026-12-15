//! RV64 implementation of EVM `ADD`.
//!
//! Standalone assembly and the metered stack wrapper share the pointer-based leaf.
//! The wrapper calls its local copy with `jal ra` and resumes at the `s1` update.

use std::fmt::Write;

use super::arithmetic::generate_symbolic_arithmetic;
use crate::{compiler::symbolic::SymbolicFragment, rv64::verify::ArithmeticCore};

pub(crate) fn generate_symbolic_add(index: usize, continuation: String) -> SymbolicFragment {
    generate_symbolic_arithmetic(index, continuation, write_add_core, ArithmeticCore::Add)
}

pub(crate) fn generate_add() -> String {
    let mut asm = String::from(
        ".text\n\
         .p2align 2\n\
         .globl evm_add\n\
         .type evm_add, @function\n\
         evm_add:\n",
    );
    write_add_core(&mut asm);
    asm.push_str(".size evm_add, .-evm_add\n");
    asm
}

fn write_add_core(asm: &mut String) {
    asm.push_str("    li t3, 0\n");
    for offset in [0, 8, 16, 24] {
        writeln!(
            asm,
            "    ld t0, {offset}(a0)\n\
             \x20   ld t1, {offset}(a1)\n\
             \x20   add t2, t0, t1\n\
             \x20   sltu t4, t2, t0\n\
             \x20   add t2, t2, t3\n\
             \x20   sltu t5, t2, t3\n\
             \x20   or t3, t4, t5\n\
             \x20   sd t2, {offset}(a2)"
        )
        .expect("writing to a String cannot fail");
    }
    asm.push_str("    ret\n");
}
