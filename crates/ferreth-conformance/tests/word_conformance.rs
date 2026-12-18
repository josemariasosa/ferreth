use ferreth_compiler::{
    compiler::compile_evm_bytecode,
    execution::random_u256,
    orchestrator::{OrchestratorError, execute_guest_evm_bytecode_with_initial_stack},
    rv64::{guest::GuestExecutionStatus, memory::EVM_STACK_REGION},
};
use revm::{
    interpreter::{InstructionResult, interpreter_types::Jumps},
    primitives::U256,
};

#[path = "support/revm_frame.rs"]
mod revm_frame;

const WORD_OPS: [u8; 10] = [0x10, 0x11, 0x12, 0x14, 0x15, 0x16, 0x17, 0x19, 0x1b, 0x1c];
const IMPLEMENTATION_OPS: &[u8] = &[0x10, 0x11, 0x12, 0x14, 0x15, 0x16, 0x17, 0x19];

fn arity(opcode: u8) -> usize {
    if matches!(opcode, 0x15 | 0x19) { 1 } else { 2 }
}

fn seed(depth: usize) -> Vec<U256> {
    (1..=depth as u64)
        .map(|i| U256::from_limbs([i, !i, i << 32, 0x8000_0000_0000_0000 | i]))
        .collect()
}

fn signed_less(a: U256, b: U256) -> bool {
    let a_negative = a.as_limbs()[3] >> 63 != 0;
    let b_negative = b.as_limbs()[3] >> 63 != 0;
    if a_negative != b_negative {
        a_negative
    } else {
        a < b
    }
}

fn result_word(opcode: u8, a: U256, b: U256) -> U256 {
    match opcode {
        0x10 => U256::from(a < b),
        0x11 => U256::from(a > b),
        0x12 => U256::from(signed_less(a, b)),
        0x14 => U256::from(a == b),
        0x15 => U256::from(a == U256::ZERO),
        0x16 => a & b,
        0x17 => a | b,
        0x19 => U256::MAX ^ a,
        0x1b | 0x1c if a >= U256::from(256) => U256::ZERO,
        0x1b => b << a.to::<usize>(),
        0x1c => b >> a.to::<usize>(),
        _ => unreachable!(),
    }
}

fn expected(opcode: u8, initial: &[U256], gas: u64) -> (u64, Vec<U256>) {
    if gas < 3 {
        return (3, initial.to_vec());
    }
    let n = arity(opcode);
    if initial.len() < n {
        return (2, initial.to_vec());
    }
    let a = initial[initial.len() - 1];
    let b = if n == 2 {
        initial[initial.len() - 2]
    } else {
        U256::ZERO
    };
    let mut stack = initial[..initial.len() - n].to_vec();
    stack.push(result_word(opcode, a, b));
    (0, stack)
}

fn semantic_seeds(opcode: u8) -> Vec<Vec<U256>> {
    let sign = U256::from(1) << 255usize;
    let pattern = U256::from_limbs([
        0x0123_4567_89ab_cdef,
        0xaaaa_5555_aaaa_5555,
        0xfedc_ba98_7654_3210,
        0x8000_0000_0000_0011,
    ]);
    let edges = [
        U256::ZERO,
        U256::from(1),
        U256::MAX,
        sign,
        sign - U256::from(1),
        sign + U256::from(1),
        pattern,
        !pattern,
    ];
    let mut rows = Vec::new();
    if matches!(opcode, 0x1b | 0x1c) {
        for count in 0..=257u64 {
            rows.push(vec![pattern, U256::from(count)]);
        }
        for bit in [64, 128, 192, 255] {
            let count = U256::from(1) << bit;
            rows.push(vec![U256::MAX, count]);
            rows.push(vec![sign, count | U256::from(1)]);
        }
        rows.push(vec![U256::MAX, U256::MAX]);
        for count in [0, 1, 63, 64, 65, 127, 128, 129, 191, 192, 193, 255, 256] {
            for value in edges {
                rows.push(vec![value, U256::from(count)]);
            }
        }
    } else if arity(opcode) == 1 {
        for a in edges {
            rows.push(vec![a]);
        }
        for bit in 0..256usize {
            rows.push(vec![U256::from(1) << bit]);
        }
    } else {
        for a in edges {
            for b in edges {
                rows.push(vec![b, a]);
            }
        }
        for bit in [0, 63, 64, 127, 128, 191, 192, 254, 255] {
            let high = U256::from(1) << bit;
            for (a, b) in [
                (high, high - U256::from(1)),
                (high, high ^ U256::MAX),
                (pattern, pattern ^ high),
            ] {
                rows.push(vec![b, a]);
                rows.push(vec![a, b]);
            }
        }
    }
    let mut rng = 0x3140_70d5_1234_5678;
    for _ in 0..32 {
        rows.push((0..arity(opcode)).map(|_| random_u256(&mut rng)).collect());
    }
    rows
}

fn cases(opcode: u8) -> Vec<(Vec<U256>, u64)> {
    let mut rows = Vec::new();
    for depth in [0, 1, 2, 3, 1023, 1024] {
        for gas in [0, 1, 2, 3, 4, 1 << 63, u64::MAX] {
            rows.push((seed(depth), gas));
        }
    }
    rows.extend(semantic_seeds(opcode).into_iter().map(|stack| (stack, 3)));
    rows
}

fn check_reference(opcode: u8, initial: &[U256], gas: u64, index: usize) {
    let id = format!(
        "opcode={opcode:02x} row={index} depth={} gas={gas}",
        initial.len()
    );
    let (exception, stack) = expected(opcode, initial, gas);
    let (interpreter, raw) = revm_frame::run_cancun_frame(&id, &[opcode, 0], initial, gas).unwrap();
    let reason = match exception {
        0 => InstructionResult::Stop,
        2 => InstructionResult::StackUnderflow,
        3 => InstructionResult::OutOfGas,
        _ => unreachable!(),
    };
    assert_eq!(raw.result, reason, "{id}");
    let settled = if exception == 0 {
        raw.gas.remaining()
    } else {
        0
    };
    assert_eq!(settled, if exception == 0 { gas - 3 } else { 0 }, "{id}");
    assert_eq!(interpreter.stack.data(), &stack, "{id} raw stack");
    println!(
        "{id} raw={:?} pc={} raw_remaining={} settled={settled} raw_stack_depth={} raw_stack_top={:?}",
        raw.result,
        interpreter.bytecode.pc(),
        raw.gas.remaining(),
        stack.len(),
        stack.last()
    );
}

#[test]
fn word_reference_matrix() {
    let mut total = 0;
    for opcode in WORD_OPS {
        let rows = cases(opcode);
        for (index, (initial, gas)) in rows.iter().enumerate() {
            check_reference(opcode, initial, *gas, index);
        }
        println!("reference opcode={opcode:02x} rows={}", rows.len());
        total += rows.len();
    }
    println!("reference total={total}");
}

fn eels_cases(opcode: u8) -> Vec<(Vec<U256>, u64)> {
    let mut rows: Vec<_> = semantic_seeds(opcode)
        .into_iter()
        .take(8)
        .map(|stack| (stack, 3))
        .collect();
    for depth in [arity(opcode) - 1, arity(opcode)] {
        for gas in [2, 3, 4] {
            rows.push((seed(depth), gas));
        }
    }
    if matches!(opcode, 0x1b | 0x1c) {
        let directed = semantic_seeds(opcode);
        for index in [
            63, 64, 65, 127, 128, 129, 191, 192, 193, 255, 256, 257, 258, 260, 262, 264, 266,
        ] {
            rows.push((directed[index].clone(), 3));
        }
    }
    if arity(opcode) == 2 && !matches!(opcode, 0x1b | 0x1c) {
        let directed = semantic_seeds(opcode);
        // Include both operand orders, equal nonzero words and sign boundaries.
        for index in [8, 9, 24, 25, 31, 32, 35, 44, 54, 55, 56, 63, 64, 65] {
            rows.push((directed[index].clone(), 3));
        }
    }
    rows
}

fn prefix(opcode: u8, initial: &[U256], available: u64) -> (Vec<u8>, u64) {
    let mut code = Vec::new();
    for word in initial {
        code.push(0x7f);
        code.extend(word.to_be_bytes::<32>());
    }
    code.extend([opcode, 0]);
    (code, 3 * initial.len() as u64 + available)
}

#[test]
fn word_eels_vectors() {
    println!(); // Separate the first vector from the Rust test harness prefix.
    // Emit a compact, deterministic subset of the same cases for the EELS runner.
    for opcode in WORD_OPS {
        for (initial, available) in eels_cases(opcode) {
            let (exception, stack) = expected(opcode, &initial, available);
            let (code, gas) = prefix(opcode, &initial, available);
            let (interpreter, raw) =
                revm_frame::run_cancun_frame("EELS prefix", &code, &[], gas).unwrap();
            assert_eq!(
                raw.result,
                match exception {
                    0 => InstructionResult::Stop,
                    2 => InstructionResult::StackUnderflow,
                    3 => InstructionResult::OutOfGas,
                    _ => unreachable!(),
                }
            );
            if exception == 0 {
                assert_eq!(raw.gas.remaining(), available - 3);
                assert_eq!(interpreter.stack.data(), &stack);
            }
            let code_hex: String = code.iter().map(|b| format!("{b:02x}")).collect();
            let stack_hex = stack
                .iter()
                .map(|w| format!("{w:x}"))
                .collect::<Vec<_>>()
                .join(",");
            println!(
                "WORD_EELS {code_hex} {gas} {exception} {} {stack_hex}",
                if exception == 0 { available - 3 } else { 0 }
            );
        }
    }
}

#[test]
fn comparison_bitwise_admission() {
    let mut failures = Vec::new();
    for &opcode in IMPLEMENTATION_OPS {
        if let Err(e) = compile_evm_bytecode(&[0x60, opcode, opcode, 0]) {
            failures.push(format!("{opcode:02x}: {e}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    for opcode in [0x13, 0x18, 0x1a, 0x1b, 0x1c, 0x1d] {
        assert!(compile_evm_bytecode(&[opcode]).is_err());
    }
}

#[test]
fn comparison_bitwise_differential() {
    for &opcode in IMPLEMENTATION_OPS {
        for (index, (initial, gas)) in cases(opcode).into_iter().enumerate() {
            let id = format!(
                "opcode={opcode:02x} row={index} depth={} gas={gas}",
                initial.len()
            );
            check_reference(opcode, &initial, gas, index);
            let (exception, stack) = expected(opcode, &initial, gas);
            let result = execute_guest_evm_bytecode_with_initial_stack(&[opcode, 0], &initial, gas)
                .unwrap_or_else(|e| panic!("{id}: {e:?}"));
            let guest = result.guest_result();
            assert_eq!(
                guest.status(),
                if exception == 0 {
                    GuestExecutionStatus::Normal
                } else {
                    GuestExecutionStatus::GuestException
                },
                "{id}"
            );
            assert_eq!(guest.exception_code(), exception, "{id}");
            let remaining = if exception == 0 { gas - 3 } else { 0 };
            assert_eq!(
                (guest.gas_limit(), guest.remaining_gas(), guest.gas_used()),
                (gas, remaining, gas - remaining),
                "{id}"
            );
            assert_eq!(guest.stack(), &stack, "{id}");
            assert_eq!(
                guest.final_s1(),
                EVM_STACK_REGION.start() + 32 * stack.len() as u64,
                "{id}"
            );
            assert!(result.instruction_metrics().total() <= result.machine_code().len() as u64 / 4);
        }
    }
    assert!(matches!(
        execute_guest_evm_bytecode_with_initial_stack(&[0x15], &seed(1025), 3),
        Err(OrchestratorError::InitialStackTooDeep { depth: 1025 })
    ));
}

#[test]
fn comparison_bitwise_prefixed_eels_rows() {
    let mut count = 0;
    for &opcode in IMPLEMENTATION_OPS {
        for (initial, available) in eels_cases(opcode) {
            let (code, gas) = prefix(opcode, &initial, available);
            let (exception, stack) = expected(opcode, &initial, available);
            let result = execute_guest_evm_bytecode_with_initial_stack(&code, &[], gas).unwrap();
            let guest = result.guest_result();
            assert_eq!(guest.exception_code(), exception);
            assert_eq!(guest.stack(), &stack);
            let remaining = if exception == 0 { available - 3 } else { 0 };
            assert_eq!(
                (guest.gas_limit(), guest.remaining_gas(), guest.gas_used()),
                (gas, remaining, gas - remaining)
            );
            count += 1;
        }
    }
    assert_eq!(count, 196);
}

#[test]
fn comparison_bitwise_gas_successor_and_retired_slot_reuse() {
    for &opcode in IMPLEMENTATION_OPS {
        let initial = seed(3);
        let (_, mut success) = expected(opcode, &initial, 3);
        let code = [opcode, 0x5a, 0x50];
        for gas in [4, 5, 6, 7, 8] {
            let (interpreter, raw) =
                revm_frame::run_cancun_frame("word GAS POP", &code, &initial, gas).unwrap();
            let result =
                execute_guest_evm_bytecode_with_initial_stack(&code, &initial, gas).unwrap();
            let guest = result.guest_result();
            if gas >= 7 {
                assert_eq!(raw.result, InstructionResult::Stop);
                assert_eq!(guest.exception_code(), 0);
                assert_eq!(guest.stack(), &success);
                assert_eq!(guest.stack(), interpreter.stack.data());
                assert_eq!(guest.remaining_gas(), gas - 7);
            } else {
                assert_eq!(raw.result, InstructionResult::OutOfGas);
                assert_eq!(guest.exception_code(), 3);
                assert_eq!(guest.remaining_gas(), 0);
                if gas >= 5 {
                    success.push(U256::from(gas - 5));
                }
                assert_eq!(guest.stack(), &success);
                if gas >= 5 {
                    success.pop();
                }
            }
        }
    }
}
