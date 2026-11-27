use Instruction::{Add, Push, Sub};
use ferreth_compiler::{
    Instruction, Opcode, decode,
    execution::{DEFAULT_RANDOM_SEED, Rv64Runner, directed_cases, hex, random_u256},
    orchestrator::execute_guest_evm_bytecode_with_initial_stack,
    rv64::guest::GuestExecutionStatus,
};
use ferreth_conformance::{run_evm, run_evm_bytecode};
use revm::{interpreter::InstructionResult, primitives::U256};

#[path = "support/arithmetic.rs"]
mod arithmetic;
use arithmetic::next_program_random;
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

fn assert_canonical_arithmetic(
    label: &str,
    code: &[u8],
    seed_stack: &[U256],
    budget: u64,
    used: u64,
    expected_stack: Option<&[U256]>,
) {
    let context = format!("{label}; code={code:02x?}; seed stack={seed_stack:x?}; budget={budget}");
    let (reference, raw) =
        run_cancun_frame(label, code, seed_stack, budget).unwrap_or_else(|error| panic!("{error}"));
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
    let program = decode(&code).expect("decode sample bytecode");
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
