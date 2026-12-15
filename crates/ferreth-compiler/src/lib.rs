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
mod hex;
pub mod orchestrator;
pub mod rv64;
mod standalone_arithmetic;

pub(crate) use decoder::push_width;
pub use decoder::{decode, decode_detailed, DecodeError, DecodedInstruction, Instruction};
pub use standalone_arithmetic::Opcode;
