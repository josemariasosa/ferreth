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
            initialize_guest_state, read_guest_result, read_resource_request,
            read_verified_guest_result, write_evm_word, GuestInitializationError, GuestMemoryError,
            GuestResult, GuestResultError, GuestTerminalRoute,
        },
        memory::{
            LayoutError, ENTRY_PC, EVM_STACK_CAPACITY, EVM_STACK_REGION, EXIT_PC, UNASSIGNED_REGION,
        },
        verify::VerifiedImage,
    },
};
use alloy_primitives::U256;

/// rvemu version used to execute linked guest programs.
pub const EXECUTOR_IDENTITY: &str = "rvemu 0.0.11";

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
    /// The guest could pay for the requested extent, which exceeds the bound window.
    MemoryCapacityExceeded {
        requested_words: u64,
        available_words: u64,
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

/// Executes one isolated EVM `PUSH1` through the RV64 guest ABI.
///
/// The host starts with an empty EVM stack. The returned program presentation
/// is the linked program actually loaded into rvemu, not a separate display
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

/// Executes a supported Cancun EVM frame with an empty stack and a `u64` budget.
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
    execute_guest_evm_bytecode_with_initial_stack(bytecode, &[], gas_limit)
}

/// Executes supported bytecode once with a host-provided valid initial stack.
///
/// This is test-facing ABI setup; compilation itself never interprets EVM
/// operations. It also exposes ADD's zero- and one-word underflow paths.
pub fn execute_guest_evm_bytecode_with_initial_stack(
    bytecode: &[u8],
    initial_stack: &[U256],
    gas_limit: u64,
) -> Result<OrchestratorResult, OrchestratorError> {
    execute_linked_program(compile_evm_bytecode(bytecode)?, initial_stack, gas_limit)
}

fn execute_linked_program(
    linked: CompiledRv64Program,
    initial_stack: &[U256],
    gas_limit: u64,
) -> Result<OrchestratorResult, OrchestratorError> {
    let (assembly, image) = linked.into_parts();
    execute_verified_program(
        assembly,
        image,
        UNASSIGNED_REGION.size(),
        initial_stack,
        gas_limit,
    )
}

fn execute_verified_program(
    assembly: String,
    image: VerifiedImage,
    window_bytes: u64,
    initial_stack: &[U256],
    gas_limit: u64,
) -> Result<OrchestratorResult, OrchestratorError> {
    let parts = image.into_execution_parts(window_bytes)?;
    execute_program(
        assembly,
        parts.bytes,
        PublisherStops {
            entries: &parts.publisher_pcs,
            terminal_routes: Some(&parts.terminal_routes),
            resource_pc: parts.resource_pc,
            available_words: parts.available_words,
        },
        initial_stack,
        gas_limit,
    )
}

struct PublisherStops<'a> {
    entries: &'a [u64],
    terminal_routes: Option<&'a [Option<GuestTerminalRoute>]>,
    resource_pc: Option<u64>,
    available_words: u64,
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
            available_words: 0,
        },
        initial_stack,
        gas_limit,
    )
}

fn execute_program(
    assembly: String,
    machine_code: Vec<u8>,
    stops: PublisherStops<'_>,
    initial_stack: &[U256],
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
    initialize_guest_state(&mut executor, gas_limit)?;

    for (slot, word) in initial_stack.iter().copied().enumerate() {
        write_evm_word(&mut executor, slot, word)?;
    }
    let initial_s1 = EVM_STACK_REGION.start()
        + u64::try_from(initial_stack.len()).expect("stack capacity fits u64") * 32;
    executor.write_register(IntegerRegister::EVM_STACK_NEXT_FREE, initial_s1);

    let instruction_limit = u64::try_from(machine_code.len() / 4).expect("code length fits u64");
    // Stop before the dynamically selected publisher, then execute that
    // publisher to the sentinel. Both component counts are observed by rvemu.
    let body_report = executor.execute_until(ENTRY_PC, stops.entries, instruction_limit)?;
    let termination_limit = instruction_limit
        .checked_sub(body_report.executed_instructions)
        .ok_or(OrchestratorError::ExecutionAccounting {
            total: body_report.executed_instructions,
            termination: 0,
        })?;
    let termination_report = executor.execute(body_report.exit_pc, EXIT_PC, termination_limit)?;
    if let Some(requested_words) = read_resource_request(
        &termination_report,
        stops.resource_pc == Some(body_report.exit_pc),
        stops.available_words,
        |address, record| executor.read_memory(address, record),
    )? {
        return Err(OrchestratorError::MemoryCapacityExceeded {
            requested_words,
            available_words: stops.available_words,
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
            stops.available_words,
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
mod tests {
    use super::*;
    use crate::rv64::guest::GuestExecutionStatus;
    use crate::rv64::verify::Fragment;

    #[test]
    fn verified_execution_requires_the_selected_window_even_at_equal_capacity() {
        let stop = compile_evm_bytecode(&[0x00]).unwrap();
        let verified = VerifiedImage::new(
            stop.machine_code().to_vec(),
            [Fragment::Stop].into_iter(),
            stop.termination_entry_pcs().to_vec(),
            65,
        )
        .unwrap();

        // The two windows round to the same usable extent. The requested
        // window must still equal the one attached to the verified image.
        assert_eq!(
            execute_verified_program(String::new(), verified.clone(), 64, &[], u64::MAX),
            Err(OrchestratorError::Layout(
                LayoutError::EvmMemoryWindowMismatch {
                    verified_bytes: 65,
                    requested_bytes: 64,
                }
            )),
        );

        let directed =
            execute_verified_program(stop.assembly().to_owned(), verified, 65, &[], u64::MAX)
                .unwrap();
        assert_eq!(
            directed,
            execute_guest_evm_bytecode(&[0x00], u64::MAX).unwrap()
        );
    }

    #[test]
    fn raw_program_enforces_one_instruction_limit() {
        let self_loop = 0x0000_006f_u32.to_le_bytes(); // jal zero, 0

        assert_eq!(
            execute_raw_program(String::new(), self_loop.to_vec(), &[EXIT_PC], &[], 0),
            Err(OrchestratorError::Executor(
                ExecutorError::InstructionLimitExceeded {
                    limit: 1,
                    executed_instructions: 1,
                }
            ))
        );
    }

    #[test]
    fn raw_program_enforces_multi_word_body_limit() {
        let machine_code = [0x0000_0013_u32, 0x0000_0013, 0x0000_006f] // nop; nop; jal zero, 0
            .into_iter()
            .flat_map(u32::to_le_bytes)
            .collect();

        assert_eq!(
            execute_raw_program(String::new(), machine_code, &[EXIT_PC], &[], 0),
            Err(OrchestratorError::Executor(
                ExecutorError::InstructionLimitExceeded {
                    limit: 3,
                    executed_instructions: 3,
                }
            ))
        );
    }

    #[test]
    fn publisher_exhausts_only_the_budget_left_by_the_body() {
        let stop = compile_evm_bytecode(&[0x00]).expect("compile STOP");
        let mut machine_code = stop.machine_code().to_vec();
        // STOP spends one of ten words reaching the publisher. Replace the
        // final exit jump so even published metadata cannot authorize a result.
        machine_code
            .last_chunk_mut::<4>()
            .expect("publisher exit word")
            .copy_from_slice(&0x0000_006f_u32.to_le_bytes()); // jal zero, 0

        assert_eq!(
            execute_raw_program(
                String::new(),
                machine_code,
                stop.termination_entry_pcs(),
                &[],
                0,
            ),
            Err(OrchestratorError::Executor(
                ExecutorError::InstructionLimitExceeded {
                    limit: 9,
                    executed_instructions: 9,
                }
            ))
        );
    }

    #[test]
    fn full_stack_overflow_publishes_an_exception_without_mutating_the_stack() {
        let initial_stack = (0..EVM_STACK_CAPACITY)
            .map(|slot| U256::from(slot + 1))
            .collect::<Vec<_>>();
        let result =
            execute_guest_evm_bytecode_with_initial_stack(&[0x60, 5], &initial_stack, u64::MAX)
                .expect("full-stack PUSH1 reaches the guest exception exit");

        assert_eq!(
            result.guest_result().status(),
            GuestExecutionStatus::GuestException
        );
        assert_eq!(
            result.guest_result().exception_code(),
            crate::compiler::PROVISIONAL_STACK_OVERFLOW_EXCEPTION_CODE
        );
        assert_eq!(result.guest_result().final_s1(), EVM_STACK_REGION.end());
        assert_eq!(result.guest_result().stack(), initial_stack);
        assert_eq!(result.guest_result().remaining_gas(), 0);
        assert_eq!(result.guest_result().gas_used(), u64::MAX);
        assert_eq!(result.instruction_metrics().opcode_body(), 11);
        assert_eq!(result.instruction_metrics().guest_termination(), 10);
        assert_eq!(result.instruction_metrics().total(), 21);
    }

    #[test]
    fn push1_normal_execution_publishes_rv64_stack_results() {
        for immediate in [0, 5, u8::MAX] {
            let result = execute_guest_evm_bytecode(&[0x60, immediate], u64::MAX)
                .expect("PUSH1 completes through RV64");

            assert_eq!(result.guest_result().status(), GuestExecutionStatus::Normal);
            assert_eq!(result.guest_result().exception_code(), 0);
            assert_eq!(result.guest_result().stack(), &[U256::from(immediate)]);
            assert_eq!(
                result.guest_result().final_s1(),
                EVM_STACK_REGION.start() + 32
            );
            assert_eq!(result.instruction_metrics().opcode_body(), 17);
            assert_eq!(result.instruction_metrics().guest_termination(), 9);
            assert_eq!(result.instruction_metrics().total(), 26);
        }
    }

    #[test]
    fn isolated_arithmetic_uses_the_canonical_metered_image() {
        for (opcode, execute) in [
            (0x01, execute_guest_add as fn(U256, U256) -> _),
            (0x03, execute_guest_sub),
        ] {
            let compiled = compile_evm_bytecode(&[opcode]).unwrap();
            let isolated = execute(U256::from(2), U256::from(3)).unwrap();

            assert_eq!(
                compiled.termination_entry_pcs(),
                [ENTRY_PC + 204, ENTRY_PC + 240, ENTRY_PC + 280]
            );
            assert_eq!(compiled.machine_code().len(), 320);
            assert_eq!(isolated.machine_code(), compiled.machine_code());
            assert_eq!(isolated.assembly(), compiled.assembly());
        }
    }

    #[test]
    fn linked_assembly_reassembles_to_the_loaded_machine_code() {
        let linked = compile_evm_bytecode(&[0x60, 5]).expect("link PUSH1");
        assert_eq!(
            asm_rs::assemble(linked.assembly(), asm_rs::Arch::Rv64)
                .expect("reassemble linked source"),
            linked.machine_code()
        );
        assert!(!linked.assembly().contains("jal zero, 0"));
    }
}

#[cfg(test)]
mod mload_tests;

#[cfg(test)]
mod mstore_tests;

#[cfg(test)]
mod return_tests;
