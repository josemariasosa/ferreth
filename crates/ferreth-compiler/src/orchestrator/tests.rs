use super::*;
use crate::rv64::guest::GuestExecutionStatus;
use crate::rv64::verify::Fragment;

#[test]
fn executor_identity_is_owned_by_backend_package_metadata() {
    assert_eq!(EXECUTOR_PACKAGE_NAME, ferrum_rv::PACKAGE_NAME);
    assert_eq!(EXECUTOR_PACKAGE_VERSION, ferrum_rv::PACKAGE_VERSION);
    assert_eq!(EXECUTOR_IDENTITY, ferrum_rv::PACKAGE_IDENTITY);

    let result = execute_guest_evm_bytecode(&[0x00], u64::MAX).expect("STOP completes");
    assert_eq!(result.executor_identity(), EXECUTOR_IDENTITY);
}

#[test]
fn verified_execution_reuses_one_image_across_admissible_windows_and_rejects_oversize() {
    let stop = compile_evm_bytecode(&[0x00]).unwrap();
    let verified = VerifiedImage::new(
        stop.machine_code().to_vec(),
        [Fragment::Stop].into_iter(),
        stop.termination_entry_pcs().to_vec(),
    )
    .unwrap();

    // One verified image runs with any admissible window (including unaligned
    // 65 bytes and exact 64 bytes) and rejects windows exceeding the aperture.
    assert_eq!(
        execute_verified_program(
            String::new(),
            verified.clone(),
            UNASSIGNED_REGION.size() + 1,
            &[],
            u64::MAX,
        ),
        Err(OrchestratorError::Layout(
            LayoutError::EvmMemoryWindowTooLarge {
                byte_len: UNASSIGNED_REGION.size() + 1,
            }
        )),
    );

    let canonical = execute_guest_evm_bytecode(&[0x00], u64::MAX).unwrap();
    for window in [0, 31, 64, 65, UNASSIGNED_REGION.size()] {
        let directed = execute_verified_program(
            stop.assembly().to_owned(),
            verified.clone(),
            window,
            &[],
            u64::MAX,
        )
        .unwrap();
        assert_eq!(directed, canonical);
    }
}

#[test]
fn raw_program_enforces_one_instruction_limit() {
    let self_loop = 0x0000_006f_u32.to_le_bytes(); // jal zero, 0

    // The test-only raw path counts complete words even with trailing bytes.
    for trailing_bytes in 0..4 {
        let mut machine_code = self_loop.to_vec();
        machine_code.resize(machine_code.len() + trailing_bytes, 0);
        assert_eq!(
            execute_raw_program(String::new(), machine_code, &[EXIT_PC], &[], 0),
            Err(OrchestratorError::Executor(
                ExecutorError::InstructionLimitExceeded {
                    limit: 1,
                    executed_instructions: 1,
                }
            ))
        );
    }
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
        asm_rs::assemble(linked.assembly(), asm_rs::Arch::Rv64).expect("reassemble linked source"),
        linked.machine_code()
    );
    assert!(!linked.assembly().contains("jal zero, 0"));
}
