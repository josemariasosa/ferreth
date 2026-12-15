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
            Self::Add => rv64::opcodes::add::generate_add(),
            Self::Sub => rv64::opcodes::sub::generate_sub(),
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

#[cfg(test)]
mod tests;
