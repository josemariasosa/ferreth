//! Whole-program compilation for bounded, straight-line Cancun frames.
//!
//! The [Cancun coverage matrix](https://github.com/josemariasosa/ferreth/blob/main/docs/opcodes-cancun.md)
//! lists the supported opcodes.
//!
//! The bytecode entry point composes symbolic guest fragments into one verified
//! RV64 image with guest-side frame metering and shared terminal publishers.

use std::fmt;

use crate::rv64::memory::{LayoutError, ENTRY_PC, EXIT_PC, RV64_INSTRUCTION_SIZE};
use crate::rv64::verify::VerifiedImage;
use crate::DecodeError;

mod publisher;
pub(crate) mod symbolic;

use publisher::Publisher;

/// ADR-002 guest exception code for EVM stack overflow.
pub const PROVISIONAL_STACK_OVERFLOW_EXCEPTION_CODE: u64 =
    crate::rv64::guest::PROVISIONAL_STACK_OVERFLOW_EXCEPTION_CODE;
/// ADR-002 guest exception code for EVM stack underflow.
pub const PROVISIONAL_STACK_UNDERFLOW_EXCEPTION_CODE: u64 =
    crate::rv64::guest::PROVISIONAL_STACK_UNDERFLOW_EXCEPTION_CODE;
/// ADR-002 guest exception code for insufficient frame gas.
pub const OUT_OF_GAS_EXCEPTION_CODE: u64 = crate::rv64::guest::OUT_OF_GAS_EXCEPTION_CODE;

/// A linked RV64 program made from the supported guest operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompiledRv64Program {
    assembly: String,
    image: VerifiedImage,
    normal_termination_instructions: u64,
    exceptional_termination_instructions: u64,
}

impl CompiledRv64Program {
    pub fn assembly(&self) -> &str {
        &self.assembly
    }

    pub fn machine_code(&self) -> &[u8] {
        self.image.bytes()
    }

    pub const fn entry_pc(&self) -> u64 {
        ENTRY_PC
    }

    pub const fn exit_pc(&self) -> u64 {
        EXIT_PC
    }

    /// Conservative instruction limit: every emitted instruction at most once.
    pub fn instruction_limit(&self) -> u64 {
        self.machine_code().len() as u64 / RV64_INSTRUCTION_SIZE
    }

    /// Number of resident RV64 words in the STOP/EOF publisher.
    pub const fn normal_termination_instructions(&self) -> u64 {
        self.normal_termination_instructions
    }

    /// Number of resident exceptional publisher words in the compiled image.
    ///
    /// Each resident overflow, underflow, or out-of-gas publisher contributes
    /// ten words. The canonical image contains 0, 20, or 30 exceptional
    /// publisher words depending on the admitted opcodes. An exceptional
    /// execution runs only its selected publisher, for ten dynamic instructions.
    pub const fn exceptional_termination_instructions(&self) -> u64 {
        self.exceptional_termination_instructions
    }

    /// RV64 PCs at which checked terminal publishers begin.
    pub fn termination_entry_pcs(&self) -> &[u64] {
        self.image.publisher_pcs()
    }

    pub(crate) fn into_parts(self) -> (String, VerifiedImage) {
        (self.assembly, self.image)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompileError {
    Decode(DecodeError),
    UnsupportedInstruction { opcode: u8, offset: usize },
    Layout(LayoutError),
    Link { description: String },
}

impl fmt::Display for CompileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Decode(error) => write!(f, "could not decode EVM bytecode: {error}"),
            Self::UnsupportedInstruction { offset, opcode } => write!(
                f,
                "EVM opcode 0x{opcode:02x} at byte offset {offset} is decoded but not supported by the RV64 compiler"
            ),
            Self::Layout(error) => write!(f, "invalid compiled guest layout: {error}"),
            Self::Link { description } => write!(f, "could not link guest program: {description}"),
        }
    }
}

impl std::error::Error for CompileError {}

impl From<LayoutError> for CompileError {
    fn from(error: LayoutError) -> Self {
        Self::Layout(error)
    }
}

impl From<DecodeError> for CompileError {
    fn from(error: DecodeError) -> Self {
        Self::Decode(error)
    }
}

/// Decodes and compiles the supported EVM bytecode subset into one RV64 executable.
///
/// The verified image is independent of the frame gas budget. EOF and
/// explicit `STOP` both reach the normal publisher without a charge.
/// RETURN terminates decoding and uses its own verified publisher.
/// Use [`crate::orchestrator::execute_guest_evm_bytecode`] to run a frame.
pub fn compile_evm_bytecode(bytecode: &[u8]) -> Result<CompiledRv64Program, CompileError> {
    symbolic::compile(bytecode)
}

fn assembly_error(error: impl fmt::Debug) -> CompileError {
    CompileError::Link {
        description: format!("RV64 assembly failed: {error:?}"),
    }
}

fn verification_error(error: String) -> CompileError {
    CompileError::Link {
        description: format!("RV64 final-image verification failed: {error}"),
    }
}
