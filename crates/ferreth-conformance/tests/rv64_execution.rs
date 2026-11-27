use Instruction::{Add, Push, Sub};
use ferreth_compiler::{
    Instruction, Opcode, decode,
    execution::{DEFAULT_RANDOM_SEED, ProgramRunner, Rv64Runner, directed_cases, hex, random_u256},
    orchestrator::execute_guest_evm_bytecode_with_initial_stack,
    rv64::guest::GuestExecutionStatus,
};
use ferreth_conformance::{run_evm, run_evm_bytecode};
use revm::{interpreter::InstructionResult, primitives::U256};

#[path = "support/revm_frame.rs"]
mod revm_frame;
use revm_frame::run_cancun_frame;

const RANDOM_CASES: usize = 1_000;

fn assert_parity(runner: &mut Rv64Runner, opcode: Opcode, label: &str, a: U256, b: U256) {
    let expected = run_evm(opcode, a, b).unwrap_or_else(|error| {
        panic!(
            "{label}; seed=0x{DEFAULT_RANDOM_SEED:016x}; a={}, b={}: {error}",
            hex(a),
            hex(b)
        )
    });
    let actual = runner.run(a, b).unwrap_or_else(|error| {
        panic!(
            "{label}; seed=0x{DEFAULT_RANDOM_SEED:016x}; a={}, b={}, expected={}: {error}",
            hex(a),
            hex(b),
            hex(expected)
        )
    });
    assert_eq!(
        expected,
        actual.result,
        "{label}; seed=0x{DEFAULT_RANDOM_SEED:016x}; a={}, b={}, expected={}, actual={}",
        hex(a),
        hex(b),
        hex(expected),
        hex(actual.result)
    );
    assert_eq!(actual.metrics.total, actual.metrics.category_sum());
}

#[test]
fn evm_add_matches_rv64() {
    let mut rv64 = Rv64Runner::new(Opcode::Add).expect("initialize RV64 execution harness");
    for case in directed_cases() {
        assert_parity(&mut rv64, Opcode::Add, case.label, case.a, case.b);
    }

    let expected = run_evm(Opcode::Add, U256::from(5), U256::from(7)).expect("execute revm ADD");
    let actual = rv64
        .run(U256::from(5), U256::from(7))
        .expect("execute RV64 ADD");
    assert_eq!(expected, U256::from(12));
    assert_eq!(actual.result, U256::from(12));
    println!("ADD(5, 7)");
    println!("revm result:  {}", hex(expected));
    println!("RV64 result:  {}", hex(actual.result));
    println!("Parity: PASS");

    let mut state = DEFAULT_RANDOM_SEED;
    for index in 0..RANDOM_CASES {
        assert_parity(
            &mut rv64,
            Opcode::Add,
            &format!("random case {index}"),
            random_u256(&mut state),
            random_u256(&mut state),
        );
    }
}

#[test]
fn evm_sub_pushes_b_before_a() {
    let result = run_evm(Opcode::Sub, U256::from(7), U256::from(5))
        .expect("execute revm SUB stack-order check");
    assert_eq!(result, U256::from(2), "EVM SUB must evaluate 7 - 5");
}

#[test]
fn revm_reference_uses_cancun_and_reports_execution_errors() {
    // Cancun transient storage is available and returns the stored value.
    let cancun = vec![
        0x60, 0x2a, 0x60, 0x00, 0x5d, 0x60, 0x00, 0x5c, 0x60, 0x00, 0x52, 0x60, 0x20, 0x60, 0x00,
        0xf3,
    ];
    assert_eq!(run_evm_bytecode(cancun), Ok(U256::from(42)));

    for (bytecode, expected) in [
        (vec![0x01], "StackUnderflow"),
        (vec![0x60, 0x00, 0x60, 0x00, 0xfd], "Revert"),
        (vec![0x00], "Success"),
        (vec![0x60, 0x01, 0x1e], "NotActivated"),
        (vec![0xef, 0x01], "OpcodeNotFound"),
    ] {
        let error = run_evm_bytecode(bytecode).expect_err("reference must reject this result");
        assert!(
            error.contains(expected),
            "expected {expected} in reference error: {error}"
        );
    }
}

#[test]
fn evm_sub_matches_rv64() {
    let mut rv64 = Rv64Runner::new(Opcode::Sub).expect("initialize RV64 execution harness");
    for case in directed_cases() {
        assert_parity(&mut rv64, Opcode::Sub, case.label, case.a, case.b);
    }

    let mut state = DEFAULT_RANDOM_SEED;
    for index in 0..RANDOM_CASES {
        let a = random_u256(&mut state);
        let b = random_u256(&mut state);
        assert_parity(
            &mut rv64,
            Opcode::Sub,
            &format!("random case {index}"),
            a,
            b,
        );
        assert_parity(
            &mut rv64,
            Opcode::Sub,
            &format!("random reverse case {index}"),
            b,
            a,
        );
    }
}

fn run_evm_program(program: &[Instruction]) -> Result<U256, String> {
    let mut bytecode = Vec::new();
    for instruction in program {
        match instruction {
            Instruction::Stop => bytecode.push(0x00),
            Push(value) => {
                bytecode.push(0x7f);
                bytecode.extend_from_slice(&value.to_be_bytes::<32>());
            }
            Add => bytecode.push(Opcode::Add.evm_byte()),
            Sub => bytecode.push(Opcode::Sub.evm_byte()),
            Instruction::Gas => panic!("legacy ProgramRunner test helper does not execute GAS"),
            Instruction::Pop => panic!("legacy ProgramRunner test helper does not execute POP"),
            Instruction::Dup1 => {
                panic!("legacy ProgramRunner test helper does not execute DUP1")
            }
        }
    }
    run_evm_arithmetic_bytecode(&bytecode)
}

fn run_evm_arithmetic_bytecode(bytecode: &[u8]) -> Result<U256, String> {
    let mut wrapped = bytecode.to_vec();
    // Return the top stack value, leaving any lower values untouched.
    wrapped.extend_from_slice(&[0x60, 0x00, 0x52, 0x60, 0x20, 0x60, 0x00, 0xf3]);
    run_evm_bytecode(wrapped)
}

fn assert_program_parity(
    runner: &mut ProgramRunner,
    program: &[Instruction],
    label: &str,
    expected: Option<U256>,
) {
    let evm = run_evm_program(program);
    let rv64 = runner.run(program);
    let context = format!(
        "{label}; seed=0x{DEFAULT_RANDOM_SEED:016x}; program={program:#?}; revm={evm:?}; RV64={rv64:?}"
    );
    let evm = evm.unwrap_or_else(|error| panic!("{context}; revm failed: {error}"));
    let rv64 = rv64.unwrap_or_else(|error| panic!("{context}; RV64 failed: {error}"));
    assert_eq!(evm, rv64, "{context}");
    if let Some(expected) = expected {
        assert_eq!(
            evm,
            expected,
            "{context}; directed expected={}",
            hex(expected)
        );
        assert_eq!(
            rv64,
            expected,
            "{context}; directed expected={}",
            hex(expected)
        );
    }
}

#[test]
fn decoded_sample_matches_revm() {
    let bytecode = [
        0x60, 0x03, 0x60, 0x07, 0x01, 0x60, 0x14, 0x60, 0x05, 0x03, 0x01,
    ];
    let program = decode(&bytecode).expect("decode sample bytecode");
    assert_eq!(
        program,
        vec![
            Push(U256::from(3)),
            Push(U256::from(7)),
            Add,
            Push(U256::from(20)),
            Push(U256::from(5)),
            Sub,
            Add
        ]
    );
    let evm = run_evm_arithmetic_bytecode(&bytecode).expect("execute original bytecode in revm");
    let rv64 = ProgramRunner::new()
        .and_then(|mut runner| runner.run(&program))
        .expect("execute decoded program in RV64");
    let expected = U256::from_limbs([u64::MAX - 4, u64::MAX, u64::MAX, u64::MAX]);
    assert_eq!(evm, expected);
    assert_eq!(rv64, expected);
    println!("decoded sample revm result: {}", hex(evm));
    println!("decoded sample RV64 result: {}", hex(rv64));
}

#[test]
fn decoded_full_width_program_matches_revm_across_limbs() {
    let operands = [
        U256::from_limbs([u64::MAX, u64::MAX, u64::MAX, 0x1234]),
        U256::from_limbs([1, 0, 0, 1]),
        U256::from_limbs([1, 0, 0, 1]),
        U256::from_limbs([0, 0, 0, 0x1236]),
    ];
    let mut bytecode = Vec::new();
    for (index, value) in operands.into_iter().enumerate() {
        bytecode.push(0x7f);
        bytecode.extend_from_slice(&value.to_be_bytes::<32>());
        if index == 1 {
            bytecode.push(0x01);
        }
    }
    bytecode.extend_from_slice(&[0x03, 0x01]);
    let program = decode(&bytecode).expect("decode full-width bytecode");
    let evm = run_evm_arithmetic_bytecode(&bytecode).expect("execute full-width bytecode in revm");
    let rv64 = ProgramRunner::new()
        .and_then(|mut runner| runner.run(&program))
        .expect("execute full-width decoded program in RV64");
    let expected = U256::from_limbs([u64::MAX, u64::MAX, u64::MAX, 0x246a]);
    assert_eq!(evm, expected);
    assert_eq!(rv64, expected);
    println!("full-width revm result: {}", hex(evm));
    println!("full-width RV64 result: {}", hex(rv64));
}

#[test]
fn mixed_arithmetic_directed_programs() {
    let n = |value: u64| U256::from(value);
    let three_limb_max = U256::from_limbs([u64::MAX, u64::MAX, u64::MAX, 0]);
    let cases = [
        (
            "ADD then SUB",
            vec![Push(n(3)), Push(n(7)), Add, Push(n(2)), Sub],
            U256::from_limbs([u64::MAX - 7, u64::MAX, u64::MAX, u64::MAX]),
        ),
        (
            "SUB then ADD",
            vec![Push(n(5)), Push(n(20)), Sub, Push(n(7)), Add],
            n(22),
        ),
        (
            "multiple dependent operations",
            vec![
                Push(n(10)),
                Push(n(25)),
                Add,
                Push(n(5)),
                Sub,
                Push(n(2)),
                Add,
            ],
            U256::from_limbs([u64::MAX - 27, u64::MAX, u64::MAX, u64::MAX]),
        ),
        (
            "overflow then underflow",
            vec![
                Push(n(1)),
                Push(U256::MAX),
                Push(n(1)),
                Add,
                Sub,
                Push(U256::ZERO),
                Add,
            ],
            U256::MAX,
        ),
        (
            "multi-limb carry then borrow",
            vec![Push(n(1)), Push(three_limb_max), Push(n(1)), Add, Sub],
            three_limb_max,
        ),
        (
            "top operand first",
            vec![Push(n(5)), Push(n(7)), Sub, Push(n(3)), Add],
            n(5),
        ),
        (
            "multiple stack values and top result",
            vec![Push(n(999)), Push(n(10)), Push(n(7)), Push(n(50)), Sub, Add],
            n(53),
        ),
    ];
    let mut runner = ProgramRunner::new().expect("initialize RV64 program runners");
    for (label, program, expected) in cases {
        assert_program_parity(&mut runner, &program, label, Some(expected));
    }
}

fn next_program_random(state: &mut u64) -> u64 {
    random_u256(state).as_limbs()[0]
}

#[test]
fn mixed_arithmetic_random_programs() {
    const PROGRAMS: usize = 500;
    let mut runner = ProgramRunner::new().expect("initialize RV64 program runners");
    let mut state = DEFAULT_RANDOM_SEED;
    for index in 0..PROGRAMS {
        let operations = 3 + (next_program_random(&mut state) % 18) as usize;
        let mut program = vec![Push(random_u256(&mut state)), Push(random_u256(&mut state))];
        let mut depth = 2;
        for operation_index in 0..operations {
            if depth < 2 || next_program_random(&mut state).is_multiple_of(4) {
                program.push(Push(random_u256(&mut state)));
                depth += 1;
            }
            let instruction = match operation_index {
                0 if index % 2 == 0 => Add,
                0 => Sub,
                1 if index % 2 == 0 => Sub,
                1 => Add,
                _ if next_program_random(&mut state).is_multiple_of(2) => Add,
                _ => Sub,
            };
            program.push(instruction);
            depth -= 1;
        }
        assert_program_parity(
            &mut runner,
            &program,
            &format!("random program {index}"),
            None,
        );
    }
}

fn assert_canonical_arithmetic(
    label: &str,
    code: &[u8],
    seed_stack: &[U256],
    budget: u64,
    used: u64,
    expected_stack: Option<&[U256]>,
) {
    let context = format!("{label}; code={code:02x?}; seed stack={seed_stack:x?}; budget={budget}");
    let (reference, raw) = run_cancun_frame(label, code, seed_stack, budget);
    assert_eq!(raw.result, InstructionResult::Stop, "{context}");
    // Normal STOP (including padded EOF) preserves the raw remaining gas.
    let reference_remaining = raw.gas.remaining();
    assert_eq!(reference_remaining, budget - used, "{context}");
    let reference_stack = reference.stack.data();
    if let Some(expected) = expected_stack {
        assert_eq!(reference_stack, expected, "{context}");
    }

    let execution = execute_guest_evm_bytecode_with_initial_stack(code, seed_stack, budget)
        .unwrap_or_else(|error| panic!("{context}; {error}"));
    let guest = execution.guest_result();
    assert_eq!(guest.status(), GuestExecutionStatus::Normal, "{context}");
    assert_eq!(guest.exception_code(), 0, "{context}");
    assert_eq!(guest.stack(), reference_stack, "{context}");
    assert_eq!(guest.gas_limit(), budget, "{context}");
    assert_eq!(guest.remaining_gas(), reference_remaining, "{context}");
    assert_eq!(guest.gas_used(), used, "{context}");
}

#[test]
fn canonical_sample_matches_complete_revm_frame() {
    let code = [0x60, 3, 0x60, 7, 1, 0x60, 20, 0x60, 5, 3, 1];
    // (7 + 3) + (5 - 20) = -5 mod 2^256.
    let expected = U256::from_limbs([u64::MAX - 4, u64::MAX, u64::MAX, u64::MAX]);
    assert_canonical_arithmetic("original sample", &code, &[], 30, 21, Some(&[expected]));
}

#[test]
fn canonical_directed_arithmetic_matches_complete_revm_frames() {
    let n = U256::from::<u64>;
    let three_limb_max = U256::from_limbs([u64::MAX, u64::MAX, u64::MAX, 0]);
    type DirectedCase<'a> = (&'a str, &'a [u8], &'a [U256], u64, &'a [U256]);
    let cases: [DirectedCase<'_>; _] = [
        (
            "ADD then SUB",
            &[0x60, 3, 0x60, 7, 1, 0x60, 2, 3],
            &[],
            15,
            &[U256::MAX - n(7)],
        ),
        (
            "SUB then ADD",
            &[0x60, 5, 0x60, 20, 3, 0x60, 7, 1],
            &[],
            15,
            &[n(22)],
        ),
        (
            "multiple dependent operations",
            &[0x60, 10, 0x60, 25, 1, 0x60, 5, 3, 0x60, 2, 1],
            &[],
            21,
            &[U256::MAX - n(27)],
        ),
        (
            "overflow then underflow",
            &[1, 3, 0x60, 0, 1],
            &[n(1), U256::MAX, n(1)],
            12,
            &[U256::MAX],
        ),
        (
            "multi-limb carry then borrow",
            &[1, 3],
            &[n(1), three_limb_max, n(1)],
            6,
            &[three_limb_max],
        ),
        (
            "top operand first",
            &[0x60, 5, 0x60, 7, 3, 0x60, 3, 1],
            &[],
            15,
            &[n(5)],
        ),
        (
            "multiple stack values",
            &[3, 1],
            &[n(999), n(10), n(7), n(50)],
            6,
            &[n(999), n(53)],
        ),
        (
            "equal maximum operands",
            &[3, 0],
            &[U256::MAX, U256::MAX],
            3,
            &[U256::ZERO],
        ),
        (
            "original wide program through first ADD",
            &[1],
            &[
                U256::from_limbs([u64::MAX, u64::MAX, u64::MAX, 0x1234]),
                U256::from_limbs([1, 0, 0, 1]),
            ],
            3,
            &[U256::from_limbs([0, 0, 0, 0x1236])],
        ),
        (
            "original wide program after the interleaved pushes",
            &[3, 1],
            &[
                U256::from_limbs([0, 0, 0, 0x1236]),
                U256::from_limbs([1, 0, 0, 1]),
                U256::from_limbs([0, 0, 0, 0x1236]),
            ],
            6,
            &[U256::from_limbs([u64::MAX, u64::MAX, u64::MAX, 0x246a])],
        ),
    ];
    for (label, code, initial_stack, used, expected) in cases {
        assert_canonical_arithmetic(label, code, initial_stack, 32, used, Some(expected));
    }
}

#[test]
fn canonical_seeded_random_arithmetic_matches_complete_revm_frames() {
    let mut state = DEFAULT_RANDOM_SEED;
    for index in 0..500 {
        let operations = 3 + (next_program_random(&mut state) % 18) as usize;
        // Seed the fold operands above two lower words that must survive.
        let stack: Vec<_> = (0..operations + 3)
            .map(|_| random_u256(&mut state))
            .collect();
        let mut code = if index % 2 == 0 {
            vec![1, 3]
        } else {
            vec![3, 1]
        };
        code.extend((2..operations).map(|_| {
            if next_program_random(&mut state).is_multiple_of(2) {
                1
            } else {
                3
            }
        }));
        if index % 2 == 0 {
            code.push(0);
        }
        let used = operations as u64 * 3;
        let budget = used + (index % 8) as u64;
        assert_canonical_arithmetic(
            &format!("seed=0x{DEFAULT_RANDOM_SEED:016x} random frame {index}"),
            &code,
            &stack,
            budget,
            used,
            None,
        );
    }
}
