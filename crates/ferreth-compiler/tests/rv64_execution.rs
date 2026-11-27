use alloy_primitives::U256;
use ferreth_compiler::{
    decode,
    execution::{ProgramRunner, Rv64Runner},
    Opcode,
};

#[test]
fn arithmetic_runners_preserve_historical_instruction_metrics() {
    let expected = (34, 8, 4, 9, 8, 4, 1, 0);
    for opcode in [Opcode::Add, Opcode::Sub] {
        let execution = Rv64Runner::new(opcode)
            .and_then(|mut runner| runner.run(U256::from(5), U256::from(7)))
            .expect("execute RV64 arithmetic routine");
        let metrics = execution.metrics;
        assert_eq!(
            (
                metrics.total,
                metrics.loads,
                metrics.stores,
                metrics.arithmetic,
                metrics.comparisons,
                metrics.logical,
                metrics.control_flow,
                metrics.other,
            ),
            expected,
            "{} instruction metrics changed",
            opcode.name()
        );
    }
}

#[test]
fn decoded_program_rejects_stack_underflow() {
    let mut runner = ProgramRunner::new().expect("initialize RV64 program runners");
    for bytecode in [&[0x01][..], &[0x60, 0x01, 0x03][..]] {
        let program = decode(bytecode).expect("decode underflow program");
        let expected_index = program.len() - 1;
        assert_eq!(
            runner.run(&program),
            Err(format!("stack underflow at instruction {expected_index}"))
        );
    }
    assert_eq!(runner.run(&[]), Err("empty result stack".to_owned()));
}

#[test]
fn canonical_frames_publish_underflow_and_empty_completion() {
    use ferreth_compiler::{
        compiler::PROVISIONAL_STACK_UNDERFLOW_EXCEPTION_CODE,
        orchestrator::execute_guest_evm_bytecode, rv64::guest::GuestExecutionStatus,
    };

    for (code, stack) in [
        (&[0x01][..], vec![]),
        (&[0x60, 0x01, 0x03][..], vec![U256::from(1)]),
    ] {
        let execution = execute_guest_evm_bytecode(code, 20).expect("execute underflow frame");
        let guest = execution.guest_result();
        assert_eq!(guest.status(), GuestExecutionStatus::GuestException);
        assert_eq!(
            guest.exception_code(),
            PROVISIONAL_STACK_UNDERFLOW_EXCEPTION_CODE
        );
        assert_eq!(guest.stack(), stack);
        assert_eq!(guest.remaining_gas(), 0);
        assert_eq!(guest.gas_used(), 20);
    }

    let execution = execute_guest_evm_bytecode(&[], 20).expect("execute empty frame");
    let guest = execution.guest_result();
    assert_eq!(guest.status(), GuestExecutionStatus::Normal);
    assert_eq!(guest.exception_code(), 0);
    assert!(guest.stack().is_empty());
    assert_eq!(guest.remaining_gas(), 20);
    assert_eq!(guest.gas_used(), 0);
}

#[test]
fn decoder_preserves_wide_immediates_that_canonical_compilation_rejects() {
    use ferreth_compiler::{
        compiler::{compile_evm_bytecode, CompileError},
        decode_detailed, DecodedInstruction, Instruction,
    };

    let limbs = [u64::MAX, 0x60_5a_80_50, 0, 0x1234];
    let value = U256::from_limbs(limbs);
    let mut code = vec![0x60, 5, 0x7f];
    code.extend(value.to_be_bytes::<32>());
    code.extend([0x01, 0x00, 0xff]);

    assert_eq!(
        decode_detailed(&code).expect("decode PUSH32 and ignore bytes after STOP"),
        [
            DecodedInstruction::Push {
                value: U256::from(5),
                opcode: 0x60,
                offset: 0
            },
            DecodedInstruction::Push {
                value,
                opcode: 0x7f,
                offset: 2
            },
            DecodedInstruction::Add { offset: 35 },
            DecodedInstruction::Stop { offset: 36 },
        ]
    );
    assert_eq!(
        decode(&code).expect("project the decoded stack program"),
        [
            Instruction::Push(U256::from(5)),
            Instruction::Push(value),
            Instruction::Add,
            Instruction::Stop
        ]
    );
    assert_eq!(
        compile_evm_bytecode(&code),
        Err(CompileError::UnsupportedInstruction {
            opcode: 0x7f,
            offset: 2
        })
    );
}
