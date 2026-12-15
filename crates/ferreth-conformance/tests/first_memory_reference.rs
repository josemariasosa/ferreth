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
