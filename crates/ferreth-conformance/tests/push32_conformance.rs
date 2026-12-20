use Instruction::{Add, Push, Sub};
use ferreth_compiler::{
    Instruction, Opcode,
    compiler::CompileError,
    execution::{DEFAULT_RANDOM_SEED, random_u256},
    orchestrator::{OrchestratorError, execute_guest_evm_bytecode_with_initial_stack},
    rv64::guest::GuestExecutionStatus,
};
use revm::{interpreter::InstructionResult, primitives::U256};

#[path = "support/arithmetic.rs"]
mod arithmetic;
#[path = "support/revm_frame.rs"]
mod revm_frame;
use arithmetic::next_program_random;
use revm_frame::run_cancun_frame;

#[derive(Default)]
struct Outcomes {
    executed: usize,
    revm_successes: usize,
    canonical_successes: usize,
    push32_rejections: usize,
    unexpected_failures: usize,
}

impl Outcomes {
    fn check(&mut self, id: &str, program: &[Instruction], expected_stack: Option<&[U256]>) {
        let bytecode = encode_program(program);
        let used = 3 * program
            .iter()
            .filter(|op| **op != Instruction::Stop)
            .count() as u64;
        let budget = used + 8;
        let reference = check_reference(id, &bytecode, budget, used, expected_stack);
        let canonical = execute_guest_evm_bytecode_with_initial_stack(&bytecode, &[], budget);
        self.executed += 1;

        let reference_ok = reference.is_ok();
        self.revm_successes += usize::from(reference_ok);
        let expected_rejection = matches!(
            canonical,
            Err(OrchestratorError::Compile(
                CompileError::UnsupportedInstruction {
                    opcode: 0x7f,
                    offset: 0,
                }
            ))
        );
        self.push32_rejections += usize::from(expected_rejection);

        let canonical_parity = match (&reference, canonical) {
            (Ok(stack), Ok(execution)) => {
                let guest = execution.guest_result();
                let actual = (
                    guest.status(),
                    guest.exception_code(),
                    guest.stack(),
                    guest.gas_limit(),
                    guest.remaining_gas(),
                    guest.gas_used(),
                );
                let expected = (
                    GuestExecutionStatus::Normal,
                    0,
                    stack.as_slice(),
                    budget,
                    budget - used,
                    used,
                );
                if actual == expected {
                    Ok(())
                } else {
                    Err(format!(
                        "frame mismatch: expected {expected:?}, got {actual:?}"
                    ))
                }
            }
            (_, Err(error)) => Err(format!("{error:?}")),
            (Err(_), Ok(_)) => Err("skipped frame comparison after reference failure".to_owned()),
        };
        self.canonical_successes += usize::from(canonical_parity.is_ok());
        let unexpected = !reference_ok || (canonical_parity.is_err() && !expected_rejection);
        self.unexpected_failures += usize::from(unexpected);
        let reference_result = match reference {
            Ok(_) => "ok".to_owned(),
            Err(error) => error,
        };
        let canonical_result = match canonical_parity {
            Ok(()) => "ok".to_owned(),
            Err(error) => error,
        };
        println!(
            "specimen={id} revm={reference_result} canonical={canonical_result} unexpected={unexpected}"
        );
        if unexpected {
            println!("  bytecode={bytecode:02x?} budget={budget}");
        }
    }

    fn require_parity(self, batch: &str, expected: usize) {
        println!(
            "batch={batch} executed={} revm_successes={} canonical_successes={} push32_rejections={} unexpected_failures={}",
            self.executed,
            self.revm_successes,
            self.canonical_successes,
            self.push32_rejections,
            self.unexpected_failures
        );
        assert_eq!(
            (
                self.executed,
                self.revm_successes,
                self.canonical_successes,
                self.push32_rejections,
                self.unexpected_failures
            ),
            (expected, expected, expected, 0, 0),
            "{batch}: every migrated specimen must pass canonical frame parity"
        );
    }
}

fn check_reference(
    id: &str,
    bytecode: &[u8],
    budget: u64,
    used: u64,
    expected_stack: Option<&[U256]>,
) -> Result<Vec<U256>, String> {
    let (interpreter, raw) = run_cancun_frame(id, bytecode, &[], budget)?;
    let stack = interpreter.stack.data().as_slice();
    let actual = (
        raw.result,
        raw.gas.limit(),
        raw.gas.remaining(),
        raw.gas.total_gas_spent(),
    );
    let expected = (InstructionResult::Stop, budget, budget - used, used);
    if actual != expected {
        return Err(format!("expected REVM frame {expected:?}, got {actual:?}"));
    }
    if let Some(expected) = expected_stack
        && stack != expected
    {
        return Err(format!("expected REVM stack {expected:x?}, got {stack:x?}"));
    }
    Ok(stack.to_vec())
}

fn encode_program(program: &[Instruction]) -> Vec<u8> {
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
            Instruction::Gas
            | Instruction::Caller
            | Instruction::CallValue
            | Instruction::CallDataLoad
            | Instruction::CallDataSize
            | Instruction::Mload
            | Instruction::Mstore
            | Instruction::Return
            | Instruction::Swap(_)
            | Instruction::Word(_) => {
                panic!("{instruction:?} is outside this replay subset")
            }
            Instruction::Pop => panic!("PUSH32 migration contains unexpected POP"),
            Instruction::Dup1 | Instruction::Dup(_) => {
                panic!("PUSH32 migration contains unexpected DUP")
            }
        }
    }
    bytecode
}

#[test]
fn push32_migrated_full_width() {
    let operands = [
        U256::from_limbs([u64::MAX, u64::MAX, u64::MAX, 0x1234]),
        U256::from_limbs([1, 0, 0, 1]),
        U256::from_limbs([1, 0, 0, 1]),
        U256::from_limbs([0, 0, 0, 0x1236]),
    ];
    let program = [
        Push(operands[0]),
        Push(operands[1]),
        Add,
        Push(operands[2]),
        Push(operands[3]),
        Sub,
        Add,
    ];
    let expected = U256::from_limbs([u64::MAX, u64::MAX, u64::MAX, 0x246a]);
    let mut outcomes = Outcomes::default();
    outcomes.check("full width", &program, Some(&[expected]));
    outcomes.require_parity("full_width", 1);
}

#[test]
fn push32_migrated_directed() {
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
    let mut outcomes = Outcomes::default();
    for (label, program, expected) in cases {
        let stack = if label == "multiple stack values and top result" {
            vec![n(999), expected]
        } else {
            vec![expected]
        };
        outcomes.check(label, &program, Some(&stack));
    }
    outcomes.require_parity("directed", 7);
}

#[test]
fn push32_migrated_random() {
    const PROGRAMS: usize = 500;
    let mut outcomes = Outcomes::default();
    let mut adds = 0;
    let mut subs = 0;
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
        adds += program.iter().filter(|&&op| op == Add).count();
        subs += program.iter().filter(|&&op| op == Sub).count();
        outcomes.check(&format!("random program {index}"), &program, None);
    }
    println!("random composition: ADD={adds} SUB={subs}");
    outcomes.require_parity("random", PROGRAMS);
}
