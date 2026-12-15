//! RV64 implementation of EVM `SUB`.
//!
//! Standalone assembly and the metered stack wrapper share the pointer-based leaf.
//! The wrapper calls its local copy with `jal ra` and resumes at the `s1` update.

use std::fmt::Write;

use super::arithmetic::generate_symbolic_arithmetic;
use crate::{compiler::symbolic::SymbolicFragment, rv64::verify::ArithmeticCore};

pub(crate) fn generate_symbolic_sub(index: usize, continuation: String) -> SymbolicFragment {
    generate_symbolic_arithmetic(index, continuation, write_sub_core, ArithmeticCore::Sub)
}

/// Generates `evm_sub`, using a0/a1 as input pointers and a2 as the output
/// pointer. Inputs and output are four little-endian u64 limbs. It clobbers
/// caller-saved t0-t5, uses no stack, and discards the final borrow.
pub(crate) fn generate_sub() -> String {
    let mut asm = String::from(
        ".text\n\
         .p2align 2\n\
         .globl evm_sub\n\
         .type evm_sub, @function\n\
         evm_sub:\n",
    );
    write_sub_core(&mut asm);
    asm.push_str(".size evm_sub, .-evm_sub\n");
    asm
}

fn write_sub_core(asm: &mut String) {
    asm.push_str("    li t3, 0\n");
    for offset in [0, 8, 16, 24] {
        writeln!(
            asm,
            "    ld t0, {offset}(a0)\n\
             \x20   ld t1, {offset}(a1)\n\
             \x20   sub t2, t0, t1\n\
             \x20   sltu t4, t0, t1\n\
             \x20   sub t0, t2, t3\n\
             \x20   sltu t5, t2, t0\n\
             \x20   or t3, t4, t5\n\
             \x20   sd t0, {offset}(a2)"
        )
        .expect("writing to a String cannot fail");
    }
    asm.push_str("    ret\n");
}
