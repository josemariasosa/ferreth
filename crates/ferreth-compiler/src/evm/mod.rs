//! Ethereum Virtual Machine (EVM) source architecture.
//!
//! Defines bytecode encoding rules independently of the compiler and its RV64 target.
//!
//! Opcode metadata describes Cancun mnemonics and PUSH immediate widths.
//! Execution decoding admits the supported subset, stops at `STOP`, and
//! zero-pads truncated PUSH immediates. Static disassembly covers the entire
//! byte stream and reports missing immediate bytes.

pub(super) mod decoder;
pub mod disassembler;
pub(super) mod opcodes;
