//! Reusable stack-aware RV64 implementation of EVM `SUB`.
//!
//! The wrapper embeds the established pointer-based `evm_sub` leaf core. Its
//! `jal ra, evm_sub` gives that core a return address at the `s1` update, so
//! the host exit sentinel in `ra` is never involved in this guest-local call.

use super::arithmetic::generate_symbolic_arithmetic;
use crate::{compiler::symbolic::SymbolicFragment, rv64::verify::ArithmeticCore, write_sub_core};

pub(crate) fn generate_symbolic_sub(index: usize, continuation: String) -> SymbolicFragment {
    generate_symbolic_arithmetic(index, continuation, write_sub_core, ArithmeticCore::Sub)
}
