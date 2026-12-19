//! RV64 arithmetic execution helpers shared by compiler and conformance tests.
//!
//! This module executes generated machine code through the RV64 executor
//! boundary; it does not execute EVM bytecode in a reference engine.

pub use crate::standalone_arithmetic::runner::{
    directed_cases, hex, random_u256, InstructionMetrics, OperandCase, Rv64Execution, Rv64Runner,
    DEFAULT_RANDOM_SEED,
};
