//! Experimental compiler for bounded, straight-line Cancun EVM frames.
//!
//! The [Cancun coverage matrix](https://github.com/josemariasosa/ferreth/blob/main/docs/opcodes-cancun.md)
//! lists the opcodes supported by the canonical compiler. The decoder
//! right-pads truncated PUSH immediates with zeros at EOF.
//!
//! Use [`compiler::compile_evm_bytecode`] for a verified RV64 image and
//! [`orchestrator::execute_guest_evm_bytecode`] for fixed-cost frame
//! execution in rvemu. Dynamic control flow, EVM memory and storage,
//! calls, and transaction accounting are outside the supported subset.

use std::fmt::Write;

pub mod compiler;
mod decoder;
pub mod disassembler;
pub mod execution;
pub mod orchestrator;
pub mod rv64;

pub(crate) use decoder::push_width;
pub use decoder::{decode, decode_detailed, DecodeError, DecodedInstruction, Instruction};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Opcode {
    Add,
    Sub,
}

impl Opcode {
    pub fn from_byte(byte: u8) -> Option<Self> {
        match byte {
            0x01 => Some(Self::Add),
            0x03 => Some(Self::Sub),
            _ => None,
        }
    }

    pub fn assembly(&self) -> String {
        match self {
            Self::Add => generate_add(),
            Self::Sub => generate_sub(),
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Add => "ADD",
            Self::Sub => "SUB",
        }
    }

    pub const fn evm_byte(self) -> u8 {
        match self {
            Self::Add => 0x01,
            Self::Sub => 0x03,
        }
    }
}

/// Adds little-endian limbs modulo 2^256.
pub fn add_u256(a: [u64; 4], b: [u64; 4]) -> [u64; 4] {
    let mut result = [0; 4];
    let mut carry = false;
    for i in 0..4 {
        let (sum, carry_a) = a[i].overflowing_add(b[i]);
        let (sum, carry_b) = sum.overflowing_add(u64::from(carry));
        result[i] = sum;
        carry = carry_a || carry_b;
    }
    result
}

/// Subtracts little-endian limbs modulo 2^256.
pub fn sub_u256(a: [u64; 4], b: [u64; 4]) -> [u64; 4] {
    let mut result = [0; 4];
    let mut borrow = false;
    for i in 0..4 {
        let (difference, borrow_a) = a[i].overflowing_sub(b[i]);
        let (difference, borrow_b) = difference.overflowing_sub(u64::from(borrow));
        result[i] = difference;
        borrow = borrow_a || borrow_b;
    }
    result
}

fn generate_add() -> String {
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

/// Generates `evm_sub`, using a0/a1 as input pointers and a2 as the output
/// pointer. Inputs and output are four little-endian u64 limbs. It clobbers
/// caller-saved t0-t5, uses no stack, and discards the final borrow.
fn generate_sub() -> String {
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

#[cfg(test)]
mod tests;
