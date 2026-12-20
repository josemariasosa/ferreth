//! Isolated opcode adapters over the canonical metered guest execution path.

use alloy_primitives::U256;

use crate::compiler::{compile_evm_bytecode, CompileError};

use super::{
    execute_guest_evm_bytecode, execute_linked_program, OrchestratorError, OrchestratorResult,
};

/// Executes one isolated EVM `PUSH1` through the RV64 guest ABI.
///
/// The host starts with an empty EVM stack. The returned program presentation
/// is the linked program actually loaded into ferrum-rv, not a separate display
/// encoding of the opcode generator.
pub fn execute_guest_push1(immediate: u8) -> Result<OrchestratorResult, OrchestratorError> {
    execute_guest_evm_bytecode(&[0x60, immediate], u64::MAX)
}

/// Executes one isolated EVM `ADD` through the RV64 guest ABI.
///
/// `a` occupies the lower stack slot and `b` the top slot, so the initialized
/// guest stack is `[a, b]`. Both the modular arithmetic and the retirement of
/// the top slot are performed by the RV64 guest code.
pub fn execute_guest_add(a: U256, b: U256) -> Result<OrchestratorResult, OrchestratorError> {
    execute_guest_add_with_initial_stack(&[a, b])
}

/// Executes the isolated guest `ADD` body with a caller-provided initial stack.
///
/// This exposes the wrapper's guest-level underflow behavior for integration
/// tests using the same bytecode compiler as the RC execution path.
pub fn execute_guest_add_with_initial_stack(
    initial_stack: &[U256],
) -> Result<OrchestratorResult, OrchestratorError> {
    let linked = compile_evm_bytecode(&[0x01]).map_err(map_compilation_error)?;
    execute_linked_program(linked, initial_stack, u64::MAX)
}

/// Executes one isolated EVM `SUB` through the RV64 guest ABI.
///
/// `a` occupies the lower stack slot and `b` the top slot, so the initialized
/// guest stack is `[a, b]`. The RV64 guest evaluates `b - a` modulo 2^256.
pub fn execute_guest_sub(a: U256, b: U256) -> Result<OrchestratorResult, OrchestratorError> {
    execute_guest_sub_with_initial_stack(&[a, b])
}

/// Executes the isolated guest `SUB` body with a caller-provided initial stack.
///
/// This is test-facing ABI setup that exposes the wrapper's guest-level
/// underflow behavior using the shared bytecode compiler.
pub fn execute_guest_sub_with_initial_stack(
    initial_stack: &[U256],
) -> Result<OrchestratorResult, OrchestratorError> {
    let linked = compile_evm_bytecode(&[0x03]).map_err(map_compilation_error)?;
    execute_linked_program(linked, initial_stack, u64::MAX)
}

fn map_compilation_error(error: CompileError) -> OrchestratorError {
    match error {
        CompileError::Layout(error) => OrchestratorError::Layout(error),
        CompileError::Link { description } => OrchestratorError::Link { description },
        error => OrchestratorError::Compile(error),
    }
}

/// Executes one isolated EVM `POP` through the shared compiled RV64 body.
pub fn execute_guest_pop() -> Result<OrchestratorResult, OrchestratorError> {
    execute_guest_pop_with_initial_stack(&[U256::ZERO])
}

/// Executes the isolated guest `POP` body with caller-provided stack words.
///
/// This uses RC's linked POP body directly, so RO does not maintain a Rust
/// implementation of the opcode or a duplicate termination path.
pub fn execute_guest_pop_with_initial_stack(
    initial_stack: &[U256],
) -> Result<OrchestratorResult, OrchestratorError> {
    execute_linked_program(compile_evm_bytecode(&[0x50])?, initial_stack, u64::MAX)
}

/// Executes one isolated EVM `DUP1` through the shared compiled RV64 body.
pub fn execute_guest_dup1() -> Result<OrchestratorResult, OrchestratorError> {
    execute_guest_dup1_with_initial_stack(&[U256::ZERO])
}

/// Executes the isolated guest `DUP1` body with a caller-provided stack.
///
/// The duplication itself is performed entirely by generated RV64 code.
pub fn execute_guest_dup1_with_initial_stack(
    initial_stack: &[U256],
) -> Result<OrchestratorResult, OrchestratorError> {
    execute_linked_program(compile_evm_bytecode(&[0x80])?, initial_stack, u64::MAX)
}
