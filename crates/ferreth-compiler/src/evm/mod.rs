//! Ethereum Virtual Machine (EVM) source architecture.
//!
//! Defines bytecode encoding rules independently of the compiler and its RV64 target.

pub(super) mod decoder;
pub(super) mod opcodes;
