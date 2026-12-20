//! Rust orchestration for isolated opcodes and supported EVM bytecode.
//!
//! Both paths compile and run a verified, metered RV64 image through the
//! shared guest ABI. Isolated opcode adapters use an implicit `u64::MAX`
//! frame budget. Use [`execute_guest_evm_bytecode`] for explicit budgets.

use std::fmt;

use crate::{
    compiler::{compile_evm_bytecode, CompileError, CompiledRv64Program},
    rv64::{
        executor::{ExecutorError, IntegerRegister, Rv64Executor, RvemuExecutor},
        guest::{
            initialize_guest_frame_state_with_partition, read_guest_result, read_resource_request,
            read_verified_guest_result, verify_frame_inputs_immutable, write_evm_word, FrameInputs,
            GuestInitializationError, GuestMemoryError, GuestResult, GuestResultError,
            GuestTerminalRoute,
        },
        memory::{
            image_word_count, FrameMemoryPartition, LayoutError, ENTRY_PC, EVM_STACK_CAPACITY,
            EVM_STACK_REGION, EXIT_PC,
        },
        verify::VerifiedImage,
    },
};
use alloy_primitives::U256;

mod isolated;

pub use isolated::{
    execute_guest_add, execute_guest_add_with_initial_stack, execute_guest_dup1,
    execute_guest_dup1_with_initial_stack, execute_guest_pop, execute_guest_pop_with_initial_stack,
    execute_guest_push1, execute_guest_sub, execute_guest_sub_with_initial_stack,
};

/// Backend package name and version reported by Cargo metadata.
pub const EXECUTOR_PACKAGE_NAME: &str = ferrum_rv::PACKAGE_NAME;
/// Backend package version reported by Cargo metadata.
pub const EXECUTOR_PACKAGE_VERSION: &str = ferrum_rv::PACKAGE_VERSION;
/// Backend package identity reported by Cargo metadata.
pub const EXECUTOR_IDENTITY: &str = RvemuExecutor::IDENTITY;

pub use crate::compiler::PROVISIONAL_STACK_UNDERFLOW_EXCEPTION_CODE;

const EBREAK: u32 = 0x0010_0073;

/// Dynamic RV64 instruction counts for one linked guest execution.
///
/// Counts cover successfully executed RV64 instructions. `opcode_body` includes
/// executed fragment instructions and transfers before the selected publisher.
/// `guest_termination` counts the instructions from publisher entry to the
/// pre-fetch exit sentinel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GuestInstructionMetrics {
    opcode_body: u64,
    guest_termination: u64,
    total: u64,
}

impl GuestInstructionMetrics {
    pub const fn opcode_body(self) -> u64 {
        self.opcode_body
    }

    pub const fn guest_termination(self) -> u64 {
        self.guest_termination
    }

    pub const fn total(self) -> u64 {
        self.total
    }
}

/// Linked RV64 image, validated guest result, and metrics for one execution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrchestratorResult {
    assembly: String,
    machine_code: Vec<u8>,
    guest_result: GuestResult,
    instruction_metrics: GuestInstructionMetrics,
    executor_identity: &'static str,
}

impl OrchestratorResult {
    /// Complete linked RV64 assembly, including the runtime exit handlers.
    pub fn assembly(&self) -> &str {
        &self.assembly
    }

    /// Complete linked RV64 instruction bytes in increasing address order.
    pub fn machine_code(&self) -> &[u8] {
        &self.machine_code
    }

    /// Guest-published terminal result retrieved after executor-observed exit.
    pub fn guest_result(&self) -> &GuestResult {
        &self.guest_result
    }

    pub const fn instruction_metrics(&self) -> GuestInstructionMetrics {
        self.instruction_metrics
    }

    pub const fn executor_identity(&self) -> &'static str {
        self.executor_identity
    }
}

/// Host failures when preparing, running, or validating a compiled guest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OrchestratorError {
    Layout(LayoutError),
    Executor(ExecutorError),
    GuestInitialization(GuestInitializationError),
    GuestMemory(GuestMemoryError),
    GuestResult(GuestResultError),
    Compile(CompileError),
    InitialStackTooDeep {
        depth: usize,
    },
    /// The guest could pay for the requested extent, which exceeds the runtime capacity (`available_memory_words`).
    MemoryCapacityExceeded {
        requested_words: u64,
        available_words: u64,
    },
    /// Frame calldata exceeds the physical unassigned guest aperture.
    CalldataCapacityExceeded {
        calldata_bytes: u64,
        available_bytes: u64,
    },
    Link {
        description: String,
    },
    ExecutionAccounting {
        total: u64,
        termination: u64,
    },
}

impl fmt::Display for OrchestratorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Layout(error) => write!(f, "invalid linked guest layout: {error}"),
            Self::Executor(error) => write!(f, "RV64 executor failure: {error}"),
            Self::GuestInitialization(error) => write!(f, "could not initialize guest: {error}"),
            Self::GuestMemory(error) => write!(f, "could not prepare guest stack: {error}"),
            Self::GuestResult(error) => write!(f, "could not retrieve guest result: {error}"),
            Self::Compile(error) => write!(f, "could not compile EVM bytecode: {error}"),
            Self::MemoryCapacityExceeded { requested_words, available_words } => write!(
                f, "guest requested {requested_words} EVM memory words with {available_words} available"
            ),
            Self::CalldataCapacityExceeded { calldata_bytes, available_bytes } => write!(
                f,
                "frame calldata of {calldata_bytes} bytes exceeds available guest aperture {available_bytes} bytes"
            ),
            Self::InitialStackTooDeep { depth } => write!(
                f,
                "initial EVM stack depth {depth} exceeds capacity {EVM_STACK_CAPACITY}"
            ),
            Self::Link { description } => {
                write!(f, "could not link isolated guest program: {description}")
            }
            Self::ExecutionAccounting { total, termination } => write!(
                f,
                "executed instruction total {total} is below termination count {termination}"
            ),
        }
    }
}

impl std::error::Error for OrchestratorError {}

impl From<LayoutError> for OrchestratorError {
    fn from(error: LayoutError) -> Self {
        Self::Layout(error)
    }
}

impl From<ExecutorError> for OrchestratorError {
    fn from(error: ExecutorError) -> Self {
        Self::Executor(error)
    }
}

impl From<GuestInitializationError> for OrchestratorError {
    fn from(error: GuestInitializationError) -> Self {
        Self::GuestInitialization(error)
    }
}

impl From<GuestMemoryError> for OrchestratorError {
    fn from(error: GuestMemoryError) -> Self {
        Self::GuestMemory(error)
    }
}

impl From<GuestResultError> for OrchestratorError {
    fn from(error: GuestResultError) -> Self {
        Self::GuestResult(error)
    }
}

impl From<CompileError> for OrchestratorError {
    fn from(error: CompileError) -> Self {
        Self::Compile(error)
    }
}

/// Executes a supported Cancun EVM frame with an empty stack, default zero
/// [`FrameInputs`], and a `u64` budget.
///
/// The verified RV64 program owns the stack and charges each positive-cost
/// opcode before stack validation. STOP and EOF complete without an additional
/// charge. RETURN pays for memory expansion and yields owned return bytes.
/// A validated guest exception has zero settled remaining gas and no success
/// reason. Compilation, executor, validation and extraction failures return
/// [`OrchestratorError`].
pub fn execute_guest_evm_bytecode(
    bytecode: &[u8],
    gas_limit: u64,
) -> Result<OrchestratorResult, OrchestratorError> {
    execute_guest_evm_bytecode_with_frame_inputs(bytecode, &FrameInputs::default(), gas_limit)
}

/// Executes a supported Cancun EVM frame with an empty stack, explicit
/// immutable [`FrameInputs`], and a `u64` budget.
pub fn execute_guest_evm_bytecode_with_frame_inputs(
    bytecode: &[u8],
    frame_inputs: &FrameInputs,
    gas_limit: u64,
) -> Result<OrchestratorResult, OrchestratorError> {
    execute_guest_evm_bytecode_with_initial_stack_and_frame_inputs(
        bytecode,
        &[],
        frame_inputs,
        gas_limit,
    )
}

/// Executes supported bytecode once with a host-provided valid initial stack
/// and default zero [`FrameInputs`].
///
/// This is test-facing ABI setup; compilation itself never interprets EVM
/// operations. It also exposes ADD's zero- and one-word underflow paths.
pub fn execute_guest_evm_bytecode_with_initial_stack(
    bytecode: &[u8],
    initial_stack: &[U256],
    gas_limit: u64,
) -> Result<OrchestratorResult, OrchestratorError> {
    execute_guest_evm_bytecode_with_initial_stack_and_frame_inputs(
        bytecode,
        initial_stack,
        &FrameInputs::default(),
        gas_limit,
    )
}

/// Executes supported bytecode once with a host-provided valid initial stack
/// and explicit immutable [`FrameInputs`].
pub fn execute_guest_evm_bytecode_with_initial_stack_and_frame_inputs(
    bytecode: &[u8],
    initial_stack: &[U256],
    frame_inputs: &FrameInputs,
    gas_limit: u64,
) -> Result<OrchestratorResult, OrchestratorError> {
    let linked = compile_evm_bytecode(bytecode)?;
    execute_linked_program_with_frame_inputs(linked, initial_stack, frame_inputs, gas_limit)
}

/// Executes an already compiled and verified program in a fresh frame with
/// explicit immutable [`FrameInputs`], initial stack, partition-derived EVM
/// memory capacity, and `u64` gas budget.
pub fn execute_compiled_program_with_frame_inputs(
    linked: &CompiledRv64Program,
    initial_stack: &[U256],
    frame_inputs: &FrameInputs,
    gas_limit: u64,
) -> Result<OrchestratorResult, OrchestratorError> {
    let (assembly, image) = linked.clone().into_parts();
    execute_verified_program_with_frame_inputs(
        assembly,
        image,
        None,
        initial_stack,
        frame_inputs,
        gas_limit,
    )
}

/// Executes an already compiled and verified program in a fresh frame with an
/// explicit EVM memory window in bytes, immutable [`FrameInputs`], initial
/// stack, and `u64` gas budget.
///
/// The verified image reads `available_memory_words = floor(memory_window_bytes / 32)`
/// from host-initialized immutable metadata, so one compiled program is reusable
/// across any admissible window disjoint from the high-end calldata reservation.
pub fn execute_compiled_program_with_memory_window(
    linked: &CompiledRv64Program,
    initial_stack: &[U256],
    frame_inputs: &FrameInputs,
    memory_window_bytes: u64,
    gas_limit: u64,
) -> Result<OrchestratorResult, OrchestratorError> {
    let (assembly, image) = linked.clone().into_parts();
    execute_verified_program_with_frame_inputs(
        assembly,
        image,
        Some(memory_window_bytes),
        initial_stack,
        frame_inputs,
        gas_limit,
    )
}

fn execute_linked_program(
    linked: CompiledRv64Program,
    initial_stack: &[U256],
    gas_limit: u64,
) -> Result<OrchestratorResult, OrchestratorError> {
    execute_linked_program_with_frame_inputs(
        linked,
        initial_stack,
        &FrameInputs::default(),
        gas_limit,
    )
}

fn execute_linked_program_with_frame_inputs(
    linked: CompiledRv64Program,
    initial_stack: &[U256],
    frame_inputs: &FrameInputs,
    gas_limit: u64,
) -> Result<OrchestratorResult, OrchestratorError> {
    let (assembly, image) = linked.into_parts();
    execute_verified_program_with_frame_inputs(
        assembly,
        image,
        None,
        initial_stack,
        frame_inputs,
        gas_limit,
    )
}

#[cfg(test)]
fn execute_verified_program(
    assembly: String,
    image: VerifiedImage,
    window_bytes: u64,
    initial_stack: &[U256],
    gas_limit: u64,
) -> Result<OrchestratorResult, OrchestratorError> {
    execute_verified_program_with_frame_inputs(
        assembly,
        image,
        Some(window_bytes),
        initial_stack,
        &FrameInputs::default(),
        gas_limit,
    )
}

fn map_partition_error(error: LayoutError) -> OrchestratorError {
    match error {
        LayoutError::CalldataCapacityExceeded {
            calldata_bytes,
            available_bytes,
        } => OrchestratorError::CalldataCapacityExceeded {
            calldata_bytes,
            available_bytes,
        },
        other => OrchestratorError::Layout(other),
    }
}

fn execute_verified_program_with_frame_inputs(
    assembly: String,
    image: VerifiedImage,
    requested_window_bytes: Option<u64>,
    initial_stack: &[U256],
    frame_inputs: &FrameInputs,
    gas_limit: u64,
) -> Result<OrchestratorResult, OrchestratorError> {
    let calldata_len =
        u64::try_from(frame_inputs.calldata().len()).expect("calldata length fits u64");
    let partition = FrameMemoryPartition::new(calldata_len, requested_window_bytes)
        .map_err(map_partition_error)?;
    let parts = image.into_execution_parts(partition);
    execute_program_with_frame_inputs(
        assembly,
        parts.bytes,
        PublisherStops {
            entries: &parts.publisher_pcs,
            terminal_routes: Some(&parts.terminal_routes),
            resource_pc: parts.resource_pc,
            partition: parts.partition,
        },
        initial_stack,
        frame_inputs,
        gas_limit,
    )
}

struct PublisherStops<'a> {
    entries: &'a [u64],
    terminal_routes: Option<&'a [Option<GuestTerminalRoute>]>,
    resource_pc: Option<u64>,
    partition: FrameMemoryPartition,
}

#[cfg(test)]
fn execute_raw_program(
    assembly: String,
    machine_code: Vec<u8>,
    termination_entry_pcs: &[u64],
    initial_stack: &[U256],
    gas_limit: u64,
) -> Result<OrchestratorResult, OrchestratorError> {
    execute_program(
        assembly,
        machine_code,
        PublisherStops {
            entries: termination_entry_pcs,
            terminal_routes: None,
            resource_pc: None,
            partition: FrameMemoryPartition::new(0, Some(0)).expect("empty partition is valid"),
        },
        initial_stack,
        gas_limit,
    )
}

#[cfg(test)]
fn execute_program(
    assembly: String,
    machine_code: Vec<u8>,
    stops: PublisherStops<'_>,
    initial_stack: &[U256],
    gas_limit: u64,
) -> Result<OrchestratorResult, OrchestratorError> {
    execute_program_with_frame_inputs(
        assembly,
        machine_code,
        stops,
        initial_stack,
        &FrameInputs::default(),
        gas_limit,
    )
}

fn execute_program_with_frame_inputs(
    assembly: String,
    machine_code: Vec<u8>,
    stops: PublisherStops<'_>,
    initial_stack: &[U256],
    frame_inputs: &FrameInputs,
    gas_limit: u64,
) -> Result<OrchestratorResult, OrchestratorError> {
    if initial_stack.len() > EVM_STACK_CAPACITY as usize {
        return Err(OrchestratorError::InitialStackTooDeep {
            depth: initial_stack.len(),
        });
    }

    let mut executor = RvemuExecutor::new()?;
    executor.load_code(&machine_code)?;
    // This makes an accidental fetch of the reserved exit slot observable as
    // an executor fault. A valid run is instead stopped by `execute` before
    // this instruction is fetched.
    executor.write_memory(EXIT_PC, &EBREAK.to_le_bytes())?;
    initialize_guest_frame_state_with_partition(
        &mut executor,
        gas_limit,
        frame_inputs,
        stops.partition,
    )?;

    for (slot, word) in initial_stack.iter().copied().enumerate() {
        write_evm_word(&mut executor, slot, word)?;
    }
    let initial_s1 = EVM_STACK_REGION.start()
        + u64::try_from(initial_stack.len()).expect("stack capacity fits u64") * 32;
    executor.write_register(IntegerRegister::EVM_STACK_NEXT_FREE, initial_s1);

    let instruction_limit = image_word_count(machine_code.len());
    // Stop before the dynamically selected publisher, then execute that
    // publisher to the sentinel. Both component counts are observed by the backend.
    let body_report = executor.execute_until(ENTRY_PC, stops.entries, instruction_limit)?;
    let termination_limit = instruction_limit
        .checked_sub(body_report.executed_instructions)
        .ok_or(OrchestratorError::ExecutionAccounting {
            total: body_report.executed_instructions,
            termination: 0,
        })?;
    let termination_report = executor.execute(body_report.exit_pc, EXIT_PC, termination_limit)?;
    let available_words = stops.partition.available_memory_words();
    if let Some(requested_words) = read_resource_request(
        &termination_report,
        stops.resource_pc == Some(body_report.exit_pc),
        available_words,
        |address, record| executor.read_memory(address, record),
    )? {
        if stops.terminal_routes.is_some() {
            verify_frame_inputs_immutable(&mut executor, frame_inputs, stops.partition)?;
        }
        return Err(OrchestratorError::MemoryCapacityExceeded {
            requested_words,
            available_words,
        });
    }
    let guest_result = if let Some(routes) = stops.terminal_routes {
        let route = stops
            .entries
            .iter()
            .zip(routes)
            .find_map(|(&pc, &route)| (pc == body_report.exit_pc).then_some(route).flatten())
            .ok_or(OrchestratorError::Link {
                description: "missing verified EVM terminal route".into(),
            })?;
        read_verified_guest_result(
            &mut executor,
            &termination_report,
            gas_limit,
            route,
            stops.partition,
            frame_inputs,
        )?
    } else {
        read_guest_result(&mut executor, &termination_report, gas_limit)?
    };
    let total = body_report
        .executed_instructions
        .checked_add(termination_report.executed_instructions)
        .ok_or(OrchestratorError::ExecutionAccounting {
            total: u64::MAX,
            termination: termination_report.executed_instructions,
        })?;

    Ok(OrchestratorResult {
        assembly,
        machine_code,
        guest_result,
        instruction_metrics: GuestInstructionMetrics {
            opcode_body: body_report.executed_instructions,
            guest_termination: termination_report.executed_instructions,
            total,
        },
        executor_identity: EXECUTOR_IDENTITY,
    })
}

#[cfg(test)]
use crate::rv64::memory::UNASSIGNED_REGION;

#[cfg(test)]
mod tests;

#[cfg(test)]
mod frame_inputs_tests;

#[cfg(test)]
mod mload_tests;

#[cfg(test)]
mod mstore_tests;

#[cfg(test)]
mod return_tests;

#[cfg(test)]
mod runtime_capacity_tests;
