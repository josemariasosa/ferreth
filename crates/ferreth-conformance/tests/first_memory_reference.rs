use ferreth_compiler::{
    compiler::compile_evm_bytecode,
    orchestrator::{OrchestratorResult, execute_guest_evm_bytecode},
    rv64::{
        executor::{Rv64Executor, RvemuExecutor},
        guest::{GuestExecutionStatus, GuestSuccessReason, initialize_guest_state},
        memory::{EVM_STACK_REGION, METADATA_REGION},
    },
};
use revm::{
    interpreter::{InstructionResult, InstructionResult::*, interpreter_types::Jumps},
    primitives::{U256, hex},
};

#[path = "support/revm_frame.rs"]
mod revm_frame;
use revm_frame::run_cancun_frame;

const FIRST_FRAME: &str = "602a5f5260205ff3";
const ALL_ONES: &str = "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff";
const ASCENDING: &str = "0102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f20";
const REPLACEMENT: &str = "a1a2a3a4a5a6a7a8a9aaabacadaeafb0b1b2b3b4b5b6b7b8b9babbbcbdbebfc0";
const WORD_42: &str = "000000000000000000000000000000000000000000000000000000000000002a";

struct Expected {
    result: InstructionResult,
    raw_remaining: u64,
    memory_bytes: usize,
    terminal_pc: usize,
}

fn check(id: &str, code: &str, limit: u64, expected: Expected, output: &str, stack: &[u64]) {
    let bytes = hex::decode(code).expect("fixture bytecode");
    let (interpreter, raw) = run_cancun_frame(id, &bytes, &[], limit).expect("direct Cancun frame");
    let memory_bytes = interpreter.memory.len();
    let accounted_words = raw.gas.memory().words_num;
    let terminal_pc = interpreter.bytecode.pc();
    let raw_remaining = raw.gas.remaining();
    let raw_stack = interpreter.stack.data();
    println!(
        "{id} code={code} limit={limit} result={:?} output=0x{} stack={raw_stack:?} \
         active_bytes={memory_bytes} accounted_words={accounted_words} pc={terminal_pc} \
         raw_remaining={raw_remaining} raw_used={}",
        raw.result,
        hex::encode(&raw.output),
        limit - raw_remaining,
    );

    assert_eq!(raw.result, expected.result, "{id} instruction result");
    assert_eq!(raw_remaining, expected.raw_remaining, "{id} raw gas");
    assert_eq!(memory_bytes, expected.memory_bytes, "{id} active memory");
    assert_eq!(terminal_pc, expected.terminal_pc, "{id} diagnostic PC");
    assert_eq!(
        raw.output.as_ref(),
        hex::decode(output).expect("fixture output"),
        "{id} output"
    );
    if raw.result.is_ok() {
        let expected_stack: Vec<_> = stack.iter().copied().map(U256::from).collect();
        assert_eq!(raw_stack, &expected_stack, "{id} successful final stack");
        assert_eq!(accounted_words * 32, memory_bytes, "{id} active words");
    }

    let observed = execute_guest_evm_bytecode(&bytes, limit).expect("verified RV64 frame");
    let guest = observed.guest_result();
    let (reason, exception_code, settled) = match raw.result {
        Return => (Some(GuestSuccessReason::Return), 0, raw_remaining),
        Stop => (Some(GuestSuccessReason::Stop), 0, raw_remaining),
        StackUnderflow => (None, 2, 0),
        // Pinned REVM maps DUP's depth and capacity failures to StackOverflow.
        StackOverflow if id == "dup-memory-underflow" => (None, 2, 0),
        OutOfGas | MemoryOOG | InvalidOperandOOG => (None, 3, 0),
        other => panic!("{id}: unexpected reference disposition {other:?}"),
    };
    assert_eq!(guest.success_reason(), reason, "{id} success reason");
    assert_eq!(guest.exception_code(), exception_code, "{id} exception");
    assert_eq!(guest.gas_limit(), limit, "{id} frame limit");
    assert_eq!(guest.remaining_gas(), settled, "{id} settled gas");
    assert_eq!(guest.gas_used(), limit - settled, "{id} gross used");
    assert_eq!(
        guest.return_data(),
        raw.output.as_ref(),
        "{id} exact return data"
    );
    if reason.is_some() {
        assert_eq!(guest.status(), GuestExecutionStatus::Normal, "{id} status");
        assert_eq!(guest.stack(), raw_stack, "{id} successful final stack");
    } else {
        assert_eq!(
            guest.status(),
            GuestExecutionStatus::GuestException,
            "{id} status"
        );
        let preserved = match id {
            "M02" => vec![U256::from(32)],
            "M04" => vec![U256::from(42), U256::ZERO],
            "M06" => vec![U256::from(32), U256::ZERO],
            "M13" | "M14" | "M16" => vec![],
            "M15" | "M17" => vec![U256::ZERO],
            "M24" => vec![U256::from(1), U256::MAX],
            "M25" => vec![U256::ZERO, U256::MAX],
            "mload-empty-short" => vec![U256::ZERO],
            "mload-store-short" => vec![U256::from(1)],
            "mload-u64max" => vec![U256::from(u64::MAX)],
            "mload-fullwidth-max" => vec![U256::MAX],
            "mload-static-oog" | "mload-static-underflow" => vec![],
            "combined-short" => vec![U256::from(65), U256::ZERO],
            "indexed-combined-short" => vec![U256::from(7), U256::from(65), U256::ZERO],
            "dup-memory-short" => vec![U256::from(42), U256::from(32)],
            "word-memory-short" => vec![U256::from(32)],
            "combined-word-short" => vec![7, 7, 65, 0].into_iter().map(U256::from).collect(),
            "combined-word-shift-underflow" | "combined-word-shift-oog" => vec![U256::from(7)],
            "word-memory-underflow" | "word-memory-oog" => vec![U256::ONE],
            "swap-memory-short" => vec![U256::from(7), U256::from(32)],
            "dup-memory-underflow"
            | "dup-memory-oog"
            | "swap-memory-underflow"
            | "swap-memory-oog" => vec![U256::ONE],
            _ => panic!("{id}: missing Ferreth failure stack"),
        };
        assert_eq!(guest.stack(), preserved, "{id} Ferreth failure stack");
    }
    let reference_memory = interpreter.memory.slice_len(0, memory_bytes);
    compare_active_memory(id, &bytes, limit, &observed, &reference_memory);
    println!(
        "{id} Ferreth reason={reason:?} settled={} output=0x{} stack={:?} body={} publisher={} reference_memory=0x{}",
        guest.remaining_gas(),
        hex::encode(guest.return_data()),
        guest.stack(),
        observed.instruction_metrics().opcode_body(),
        observed.instruction_metrics().guest_termination(),
        hex::encode(&*reference_memory),
    );
}

// The public frame owns its returned bytes, gas, stack and reason from one
// run. Active guest memory is private. Replay the identical verified image
// solely to observe the active extent and bytes before disposal.
fn compare_active_memory(
    id: &str,
    bytecode: &[u8],
    limit: u64,
    observed: &OrchestratorResult,
    reference_memory: &[u8],
) {
    let program = compile_evm_bytecode(bytecode).unwrap();
    assert_eq!(
        program.machine_code(),
        observed.machine_code(),
        "{id} image"
    );
    let mut executor = RvemuExecutor::new().unwrap();
    executor.load_code(program.machine_code()).unwrap();
    executor
        .write_memory(program.exit_pc(), &0x0010_0073_u32.to_le_bytes())
        .unwrap();
    initialize_guest_state(&mut executor, limit).unwrap();
    let n = program.instruction_limit();
    let body = executor
        .execute_until(program.entry_pc(), program.termination_entry_pcs(), n)
        .unwrap();
    let terminal = executor
        .execute(
            body.exit_pc,
            program.exit_pc(),
            n - body.executed_instructions,
        )
        .unwrap();
    let metrics = observed.instruction_metrics();
    assert_eq!(
        body.executed_instructions,
        metrics.opcode_body(),
        "{id} replay body"
    );
    assert_eq!(
        terminal.executed_instructions,
        metrics.guest_termination(),
        "{id} replay publisher"
    );

    let mut active_words = [0; 8];
    executor
        .read_memory(METADATA_REGION.start() + 0x38, &mut active_words)
        .unwrap();
    let words = u64::from_le_bytes(active_words);
    assert_eq!(
        words * 32,
        reference_memory.len() as u64,
        "{id} replay active extent"
    );
    let mut memory = vec![0; reference_memory.len()];
    executor
        .read_memory(EVM_STACK_REGION.end(), &mut memory)
        .unwrap();
    assert_eq!(memory, reference_memory, "{id} replay active bytes");
}

// Each row pins the raw result, remaining gas, active bytes, and post-step PC.
fn expect(
    result: InstructionResult,
    raw_remaining: u64,
    memory_bytes: usize,
    terminal_pc: usize,
) -> Expected {
    Expected {
        result,
        raw_remaining,
        memory_bytes,
        terminal_pc,
    }
}

#[test]
fn mload_expands_zero_memory_at_the_exact_gas_boundary() {
    check(
        "mload-empty-exact",
        "60005100",
        9,
        expect(Stop, 0, 32, 4),
        "",
        &[0],
    );
    check(
        "mload-empty-short",
        "60005100",
        8,
        expect(MemoryOOG, 2, 0, 3),
        "",
        &[],
    );
}

#[test]
fn mload_reads_zeroed_memory_after_a_prior_frame_wrote_memory() {
    check(
        "mload-isolation-writer",
        FIRST_FRAME,
        16,
        expect(Return, 0, 32, 8),
        WORD_42,
        &[],
    );
    check(
        "mload-isolation-reader",
        "5f5100",
        8,
        expect(Stop, 0, 32, 3),
        "",
        &[0],
    );
}

#[test]
fn mload_rounds_unaligned_exclusive_ends_to_memory_words() {
    for (id, code, gas, bytes) in [
        ("mload-offset-31", "601f5100", 12, 64),
        ("mload-offset-32", "60205100", 12, 64),
        ("mload-offset-33", "60215100", 15, 96),
    ] {
        check(id, code, gas, expect(Stop, 0, bytes, 4), "", &[0]);
    }
}

#[test]
fn mload_reads_big_endian_bytes_from_unaligned_memory() {
    check(
        "mload-store-exact",
        "602a5f5260015100",
        20,
        expect(Stop, 0, 64, 8),
        "",
        &[10_752],
    );
    check(
        "mload-store-short",
        "602a5f5260015100",
        19,
        expect(MemoryOOG, 2, 32, 7),
        "",
        &[],
    );
}

#[test]
fn mload_reconstructs_all_four_big_endian_stack_limbs() {
    let code = format!("7f{ASCENDING}5f525f5100");
    let bytes = hex::decode(&code).unwrap();
    let value = U256::from_be_bytes::<32>(hex::decode(ASCENDING).unwrap().try_into().unwrap());
    let (interpreter, raw) =
        run_cancun_frame("mload-all-limbs", &bytes, &[], 16).expect("direct Cancun frame");
    assert_eq!(raw.result, Stop);
    assert_eq!(raw.gas.remaining(), 0);
    assert_eq!(interpreter.memory.len(), 32);
    assert_eq!(interpreter.stack.data(), &[value]);

    let observed = execute_guest_evm_bytecode(&bytes, 16).expect("verified MLOAD frame");
    assert_eq!(observed.guest_result().stack(), &[value]);
    let reference_memory = interpreter.memory.slice_len(0, 32);
    compare_active_memory("mload-all-limbs", &bytes, 16, &observed, &reference_memory);
}

#[test]
fn mload_composes_with_return_gas_and_word_operations() {
    check(
        "mload-return",
        "602a5f5260015160205ff3",
        25,
        expect(Return, 0, 64, 11),
        &format!("{}2a", "00".repeat(31)),
        &[10_752],
    );
    check(
        "mload-gas",
        "6000515a00",
        20,
        expect(Stop, 9, 32, 5),
        "",
        &[0, 9],
    );
    check(
        "mload-eq",
        "60005160001400",
        15,
        expect(Stop, 0, 32, 7),
        "",
        &[1],
    );
    check(
        "mload-stack-word",
        "600051600701801400",
        21,
        expect(Stop, 0, 32, 9),
        "",
        &[1],
    );
}

#[test]
fn mload_uses_full_width_offsets_without_wrapping() {
    check(
        "mload-u64max",
        "7f000000000000000000000000000000000000000000000000ffffffffffffffff51",
        1_000_000,
        expect(MemoryOOG, 999_994, 0, 34),
        "",
        &[],
    );
    check(
        "mload-fullwidth-max",
        "7fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff51",
        1_000_000,
        expect(InvalidOperandOOG, 999_994, 0, 34),
        "",
        &[],
    );
}

#[test]
fn mload_preserves_charge_first_underflow_precedence() {
    check(
        "mload-static-oog",
        "51",
        2,
        expect(OutOfGas, 0, 0, 1),
        "",
        &[],
    );
    check(
        "mload-static-underflow",
        "51",
        3,
        expect(StackUnderflow, 0, 0, 1),
        "",
        &[],
    );
}

#[test]
fn frame_and_expansion_thresholds() {
    check(
        "M01",
        FIRST_FRAME,
        16,
        expect(Return, 0, 32, 8),
        WORD_42,
        &[],
    );
    check("M02", FIRST_FRAME, 15, expect(OutOfGas, 0, 32, 7), "", &[]);
    check("M03", "602a5f5200", 11, expect(Stop, 0, 32, 5), "", &[]);
    check("M04", "602a5f5200", 10, expect(MemoryOOG, 2, 0, 4), "", &[]);
    check(
        "M05",
        "60205ff3",
        8,
        expect(Return, 0, 32, 4),
        &"00".repeat(32),
        &[],
    );
    check("M06", "60205ff3", 7, expect(MemoryOOG, 2, 0, 4), "", &[]);
    check(
        "M07",
        "602a5f52602b5f5260205ff3",
        30,
        expect(Return, 6, 32, 12),
        &format!("{}2b", "00".repeat(31)),
        &[],
    );
    check(
        "M08",
        "602a60015260215ff3",
        30,
        expect(Return, 10, 64, 9),
        &format!("00{WORD_42}"),
        &[],
    );
    check(
        "M09",
        "5f6102a05200",
        100,
        expect(Stop, 26, 704, 6),
        "",
        &[],
    );
    check(
        "M10",
        "5f6102a0525f6102c05200",
        100,
        expect(Stop, 14, 736, 11),
        "",
        &[],
    );
}

#[test]
fn combined_arithmetic_memory_cancun_dataflow() {
    let code = "602360070160016002035260415ff3";
    let output = format!("{}2a{}", "00".repeat(32), "00".repeat(32));
    check(
        "combined-exact",
        code,
        35,
        expect(Return, 0, 96, 15),
        &output,
        &[],
    );
    check(
        "combined-short",
        code,
        34,
        expect(MemoryOOG, 2, 64, 15),
        "",
        &[],
    );
}

#[test]
fn indexed_dup_memory_dataflow_and_prior_effects() {
    let code = "602a600781015f5260205ff3";
    check(
        "dup-memory-exact",
        code,
        25,
        expect(Return, 0, 32, 12),
        &format!("{}31", "00".repeat(31)),
        &[42],
    );
    check(
        "dup-memory-short",
        code,
        24,
        expect(OutOfGas, 0, 32, 11),
        "",
        &[],
    );
    let code = "602a5f52600181";
    check(
        "dup-memory-underflow",
        code,
        17,
        expect(StackOverflow, 0, 32, 7),
        "",
        &[],
    );
    check(
        "dup-memory-oog",
        code,
        16,
        expect(OutOfGas, 0, 32, 7),
        "",
        &[],
    );
}

#[test]
fn unaligned_byte_order_overlap_and_return_slices() {
    check(
        "M11",
        &format!("7f{ASCENDING}60035260426001f3"),
        30,
        expect(Return, 6, 96, 41),
        &format!("0000{ASCENDING}{}", "00".repeat(32)),
        &[],
    );
    check(
        "M12",
        &format!("7f{ASCENDING}6003527f{REPLACEMENT}601352602a600ff3"),
        40,
        expect(Return, 10, 64, 77),
        &format!("0d0e0f10{REPLACEMENT}{}", "00".repeat(6)),
        &[],
    );
    check(
        "M26",
        &format!("7f{ASCENDING}60035200"),
        30,
        expect(Stop, 15, 64, 37),
        "",
        &[],
    );
}

#[test]
fn operand_errors_and_terminal_boundaries() {
    for (id, code, limit, expected) in [
        ("M13", "52", 2, expect(OutOfGas, 0, 0, 1)),
        ("M14", "52", 9, expect(StackUnderflow, 6, 0, 1)),
        ("M15", "5f52", 10, expect(StackUnderflow, 5, 0, 2)),
        ("M16", "f3", 0, expect(StackUnderflow, 0, 0, 1)),
        ("M17", "5ff3", 7, expect(StackUnderflow, 5, 0, 2)),
        ("M18", "5f5ff3", 10, expect(Return, 6, 0, 3)),
        ("M19", "00", 10, expect(Stop, 10, 0, 1)),
        ("M20", "", 10, expect(Stop, 10, 0, 1)),
        ("M21", "5f5ff3fe602a", 10, expect(Return, 6, 0, 3)),
    ] {
        check(id, code, limit, expected, "", &[]);
    }
    check("M22", "602a", 10, expect(Stop, 7, 0, 3), "", &[42]);
    check(
        "M23",
        &format!("5f7f{ALL_ONES}f3"),
        10,
        expect(Return, 5, 0, 35),
        "",
        &[],
    );
    check(
        "M24",
        &format!("60017f{ALL_ONES}f3"),
        10,
        expect(InvalidOperandOOG, 4, 0, 36),
        "",
        &[],
    );
    check(
        "M25",
        &format!("5f7f{ALL_ONES}52"),
        10,
        expect(InvalidOperandOOG, 2, 0, 35),
        "",
        &[],
    );
}

#[test]
fn indexed_swap_memory_dataflow_and_prior_effects() {
    let code = "602a60079081015f5260205ff3";
    check(
        "swap-memory-exact",
        code,
        28,
        expect(Return, 0, 32, 13),
        &format!("{}31", "00".repeat(31)),
        &[7],
    );
    check(
        "swap-memory-short",
        code,
        27,
        expect(OutOfGas, 0, 32, 12),
        "",
        &[],
    );
    let code = "602a5f52600190";
    check(
        "swap-memory-underflow",
        code,
        17,
        expect(StackUnderflow, 0, 32, 7),
        "",
        &[],
    );
    check(
        "swap-memory-oog",
        code,
        16,
        expect(OutOfGas, 0, 32, 7),
        "",
        &[],
    );
    check(
        "swap-gas-stop",
        "60016002905a00",
        12,
        expect(Stop, 1, 0, 7),
        "",
        &[2, 1, 1],
    );
}

#[test]
fn combined_indexed_stack_arithmetic_memory_dataflow() {
    // SWAP1/DUP2 feed ADD, a second SWAP1 orders SUB's operands.
    // Store 42 at offset 1, retain 7, and return an expanded 65-byte range.
    let code = "602360079081016002600190035260415ff3";
    let output = format!("{}2a{}", "00".repeat(32), "00".repeat(32));
    check(
        "indexed-combined-exact",
        code,
        44,
        expect(Return, 0, 96, 18),
        &output,
        &[7],
    );
    check(
        "indexed-combined-short",
        code,
        43,
        expect(MemoryOOG, 2, 64, 18),
        "",
        &[],
    );
}

#[test]
fn comparison_bitwise_memory_dataflow_and_prior_effects() {
    // All eight word operations interact with SWAP, DUP, ADD and SUB. The
    // final signed predicate produces 1, which is stored and returned.
    let code = "6007600290018060010310151980176001166001146002115f125f5260205ff3";
    check(
        "word-memory-exact",
        code,
        72,
        expect(Return, 0, 32, 32),
        &format!("{}01", "00".repeat(31)),
        &[],
    );
    check(
        "word-memory-short",
        code,
        71,
        expect(OutOfGas, 0, 32, 31),
        "",
        &[],
    );
    let code = "602a5f52600110";
    check(
        "word-memory-underflow",
        code,
        17,
        expect(StackUnderflow, 0, 32, 7),
        "",
        &[],
    );
    check(
        "word-memory-oog",
        code,
        16,
        expect(OutOfGas, 0, 32, 7),
        "",
        &[],
    );
    // Full-width NOT flows into big-endian MSTORE and owned RETURN.
    let code = format!("7f{ASCENDING}195f5260205ff3");
    let output = hex::encode(
        hex::decode(ASCENDING)
            .unwrap()
            .into_iter()
            .map(|byte| !byte)
            .collect::<Vec<_>>(),
    );
    check(
        "not-memory-exact",
        &code,
        19,
        expect(Return, 0, 32, 40),
        &output,
        &[],
    );
}

#[test]
fn combined_word_memory_dataflow_and_exception_precedence() {
    // Retain 7 while the comparison/bitwise sequence computes 1. OR it
    // into the full-width pattern, shift left by 65 then right by 1,
    // and use DUP2/SWAP1 to retain a copy of 7 across the store and POP.
    let prefix = format!(
        "60076007600290018060010310151980176001166001146002115f127f{ASCENDING}1760411b60011c819060015250"
    );
    let word = "090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f210000000000000000";
    let output = format!("00{word}{}", "00".repeat(32));
    let returning = format!("{prefix}5a60415ff3");
    check(
        "combined-word-exact",
        &returning,
        110,
        expect(Return, 0, 96, 79),
        &output,
        &[7, 8],
    );
    check(
        "combined-word-short",
        &returning,
        109,
        expect(MemoryOOG, 2, 64, 79),
        "",
        &[],
    );
    for ending in ["", "00"] {
        let code = format!("{prefix}5a{ending}");
        check(
            "combined-word-stop",
            &code,
            102,
            expect(Stop, 0, 64, 76),
            "",
            &[7, 0],
        );
    }
    for shift in ["1b", "1c"] {
        let code = format!("{prefix}{shift}");
        // The sole retained word cannot satisfy either shift's depth guard.
        // Charge-first selects OOG with two gas and underflow with three.
        check(
            "combined-word-shift-oog",
            &code,
            102,
            expect(OutOfGas, 0, 64, 75),
            "",
            &[],
        );
        check(
            "combined-word-shift-underflow",
            &code,
            103,
            expect(StackUnderflow, 0, 64, 75),
            "",
            &[],
        );
    }
}
