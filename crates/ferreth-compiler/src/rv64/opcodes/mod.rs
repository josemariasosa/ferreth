//! RV64 opcode generation.
//!
//! Use [`crate::compiler::compile_evm_bytecode`]
//! to produce a complete metered image and
//! [`crate::orchestrator::execute_guest_evm_bytecode`] to execute it.

pub mod add;
mod arithmetic;
pub mod dup;
pub(crate) mod evm_return;
pub(crate) mod frame_input;
pub(crate) mod gas;
pub(crate) mod mload;
pub(crate) mod mstore;
pub mod pop;
pub mod push;
pub mod sub;
pub(crate) mod swap;
pub(crate) mod word;
