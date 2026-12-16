use ferreth_compiler::{
    compiler::compile_evm_bytecode,
    orchestrator::execute_guest_evm_bytecode,
    rv64::{
        executor::{Rv64Executor, RvemuExecutor},
        guest::{GuestExecutionStatus, initialize_guest_state, read_guest_result},
        memory::{ENTRY_PC, EVM_STACK_REGION, EXIT_PC, METADATA_REGION},
    },
};
use revm::{
    interpreter::{InstructionResult, interpreter_types::Jumps},
    primitives::{U256, hex},
};

#[path = "support/revm_frame.rs"]
mod revm_frame;

const ASCENDING: &str = "0102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f20";
const REPLACEMENT: &str = "a1a2a3a4a5a6a7a8a9aaabacadaeafb0b1b2b3b4b5b6b7b8b9babbbcbdbebfc0";

fn compare(id: &str, hex_code: &str, limit: u64, exception: Option<(u64, Vec<U256>)>) {
    let code = hex::decode(hex_code).unwrap();
    let (reference, raw) = revm_frame::run_cancun_frame(id, &code, &[], limit).unwrap();
    let raw_remaining = raw.gas.remaining();
    let reference_bytes = reference.memory.slice_len(0, reference.memory.len());
    let settled = match raw.result {
        InstructionResult::Stop => {
            assert!(exception.is_none(), "{id}");
            raw_remaining
        }
        InstructionResult::StackUnderflow => {
            assert_eq!(exception.as_ref().unwrap().0, 2, "{id}");
            0
        }
        InstructionResult::OutOfGas
        | InstructionResult::MemoryOOG
        | InstructionResult::InvalidOperandOOG => {
            assert_eq!(exception.as_ref().unwrap().0, 3, "{id}");
            0
        }
        unexpected => panic!("{id} unexpected REVM result {unexpected:?}"),
    };
    println!(
        "{id} code={hex_code} limit={limit} raw={:?} pc={} raw_remaining={raw_remaining} settled={settled} stack={:?} active_bytes={} bytes=0x{}",
        raw.result,
        reference.bytecode.pc(),
        reference.stack.data(),
        reference_bytes.len(),
        hex::encode(&*reference_bytes),
    );

    let observed = execute_guest_evm_bytecode(&code, limit).unwrap();
    let guest = observed.guest_result();
    assert_eq!(guest.remaining_gas(), settled, "{id} remaining");
    assert_eq!(guest.gas_used(), limit - settled, "{id} gross used");
    if let Some((exception_code, stack)) = exception {
        assert_eq!(guest.status(), GuestExecutionStatus::GuestException, "{id}");
        assert_eq!(guest.exception_code(), exception_code, "{id}");
        assert_eq!(guest.stack(), stack, "{id} failure-stack invariant");
    } else {
        assert_eq!(guest.status(), GuestExecutionStatus::Normal, "{id}");
        assert_eq!(guest.stack(), reference.stack.data(), "{id} stack");
    }

    // Observe exact bytes before disposing of a separate fresh executor.
    // The bytecode is compiled and independently verified by the canonical
    // compiler. Observe both reports and compare with the public execution.
    let program = compile_evm_bytecode(&code).unwrap();
    assert_eq!(program.machine_code(), observed.machine_code());
    let mut executor = RvemuExecutor::new().unwrap();
    executor.load_code(program.machine_code()).unwrap();
    executor
        .write_memory(EXIT_PC, &0x0010_0073_u32.to_le_bytes())
        .unwrap();
    initialize_guest_state(&mut executor, limit).unwrap();
    let n = program.instruction_limit();
    let body = executor
        .execute_until(ENTRY_PC, program.termination_entry_pcs(), n)
        .unwrap();
    let terminal = executor
        .execute(body.exit_pc, EXIT_PC, n - body.executed_instructions)
        .unwrap();
    assert_eq!(
        read_guest_result(&mut executor, &terminal, limit).unwrap(),
        *guest
    );
    assert_eq!(
        body.executed_instructions,
        observed.instruction_metrics().opcode_body()
    );
    assert_eq!(
        terminal.executed_instructions,
        observed.instruction_metrics().guest_termination()
    );
    let mut active = [0; 8];
    executor
        .read_memory(METADATA_REGION.start() + 0x38, &mut active)
        .unwrap();
    assert_eq!(
        u64::from_le_bytes(active) * 32,
        reference_bytes.len() as u64,
        "{id} active bytes"
    );
    let mut bytes = vec![0; reference_bytes.len()];
    executor
        .read_memory(EVM_STACK_REGION.end(), &mut bytes)
        .unwrap();
    assert_eq!(bytes, &*reference_bytes, "{id} bytes");
}

#[test]
fn mstore_cancun_thresholds_and_failure_precedence() {
    let words = |values: &[u64]| values.iter().copied().map(U256::from).collect();
    compare(
        "M02-store-prefix",
        "602a5f5260205f00",
        15,
        Some((3, words(&[32]))),
    );
    compare("M03", "602a5f5200", 11, None);
    compare("M04", "602a5f5200", 10, Some((3, words(&[42, 0]))));
    compare("M09", "5f6102a05200", 100, None);
    compare("M10", "5f6102a0525f6102c05200", 100, None);
    compare("M10-exact", "5f6102a0525f6102c05200", 86, None);
    compare(
        "M10-short",
        "5f6102a0525f6102c05200",
        85,
        Some((3, words(&[0, 704]))),
    );
    compare("M13", "52", 2, Some((3, vec![])));
    compare("M14", "52", 9, Some((2, vec![])));
    compare("M15", "5f52", 10, Some((2, words(&[0]))));
    compare(
        "M25",
        &format!("5f7f{}52", "ff".repeat(32)),
        10,
        Some((3, vec![U256::ZERO, U256::MAX])),
    );
    compare("store-gas", "602a5f525a00", 14, None);
    compare(
        "second-store-short",
        "602a5f52602b60015200",
        22,
        Some((3, words(&[43, 1]))),
    );
    compare("second-store-exact", "602a5f52602b60015200", 23, None);
}

#[test]
fn mstore_cancun_byte_order_overlap_and_zero_gaps() {
    compare("M07-store-prefix", "602a5f52602b5f5200", 30, None);
    compare("M08-store-prefix", "602a60015200", 30, None);
    compare(
        "M11-store-prefix",
        &format!("7f{ASCENDING}600352"),
        30,
        None,
    );
    compare(
        "M12-store-prefix",
        &format!("7f{ASCENDING}6003527f{REPLACEMENT}60135200"),
        40,
        None,
    );
    compare("M26", &format!("7f{ASCENDING}60035200"), 30, None);
    compare(
        "reverse-zero-overlap",
        &format!("7f{ASCENDING}6021525f601f5200"),
        80,
        None,
    );
    for offset in [31, 32, 33, 4095] {
        let bytecode = format!("7f{ASCENDING}61{offset:04x}5200");
        compare("word-or-page-edge", &bytecode, 1000, None);
    }
}
