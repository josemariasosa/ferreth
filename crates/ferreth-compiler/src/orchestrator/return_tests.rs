use super::{
    mstore_tests::{check_stack, integer_cost, metadata, read, seeded, seeded_for_window, trace},
    *,
};
use crate::rv64::{
    guest::{GuestExecutionStatus, GuestMetadataError, GuestSuccessReason},
    memory::MAX_AFFORDABLE_MEMORY_WORDS,
};

const RETURN: &[u8] = &[0xf3];

#[test]
fn return_full_width_failure_and_exact_cost_boundaries() {
    let check = |stack: &[U256], gas, expected_words| {
        let outcome = execute_guest_evm_bytecode_with_initial_stack(RETURN, stack, gas);
        if let Some(requested_words) = expected_words {
            assert_eq!(
                outcome,
                Err(OrchestratorError::MemoryCapacityExceeded {
                    requested_words,
                    available_words: UNASSIGNED_REGION.size() / 32,
                }),
            );
        } else {
            let result = outcome.unwrap();
            let guest = result.guest_result();
            assert_eq!(guest.exception_code(), 3);
            assert_eq!(guest.remaining_gas(), 0);
            assert_eq!(guest.stack(), stack);
            assert_eq!(guest.success_reason(), None);
            assert!(guest.return_data().is_empty());
        }
    };
    for bit in [64, 128, 192] {
        let wide = U256::from(1) << bit;
        check(&[wide, U256::ZERO], u64::MAX, None);
        check(&[U256::from(1), wide], u64::MAX, None);
    }
    let max_words = MAX_AFFORDABLE_MEMORY_WORDS;
    let t = max_words * 32;
    for (length, offset) in [
        (U256::MAX, U256::from(1)),
        (U256::from(1), U256::MAX),
        (U256::from(1), U256::from(u64::MAX)),
        (U256::from(t + 1), U256::ZERO),
        (U256::from(2), U256::from(t - 1)),
    ] {
        check(&[length, offset], u64::MAX, None);
    }
    for words in [
        (1 << 32) - 1,
        1 << 32,
        (1 << 32) + 1,
        (1 << 36) - 769,
        max_words,
    ] {
        let cost = u64::try_from(integer_cost(words)).unwrap();
        let stack = [U256::from(1), U256::from(words * 32 - 1)];
        check(&stack, cost - 1, None);
        check(&stack, cost, Some(words));
        check(&stack, u64::MAX, Some(words));
    }
    for gas in [(1 << 63) - 1, 1 << 63, (1 << 63) + 1] {
        for words in [(1 << 36) - 769, 1 << 36] {
            let stack = [U256::from(1), U256::from(words * 32 - 1)];
            check(
                &stack,
                gas,
                (u128::from(gas) >= integer_cost(words)).then_some(words),
            );
        }
    }
}

#[test]
fn return_rounded_capacity_follows_affordability_without_effects() {
    // Compile once and reuse the verified RETURN image across both windows.
    let program = compile_evm_bytecode(RETURN).unwrap();
    for window in [64, 65] {
        for (end, gas, route, steps, published_words) in [
            (31, 3, 4, 64, 1),
            (32, 3, 4, 64, 1),
            (33, 6, 4, 64, 2),
            (64, 6, 4, 64, 2),
            (65, 8, 2, 55, 0),
            (65, 9, 3, 58, 0),
        ] {
            let stack = [U256::from(1), U256::from(end - 1)];
            let mut executor = seeded_for_window(&program, &stack, gas, window);
            let pcs = program.termination_entry_pcs();
            let (entry, body) = trace(
                &mut executor,
                &program,
                ENTRY_PC,
                pcs,
                program.instruction_limit(),
            );
            assert_eq!(entry, pcs[route]);
            assert_eq!(body.len(), steps);
            assert_eq!(metadata(&mut executor, 0x38), published_words);
            let live = if route == 4 {
                check_stack(&mut executor, &[]);
                0
            } else {
                check_stack(&mut executor, &stack);
                gas
            };
            assert_eq!(metadata(&mut executor, 0x20), live);
            assert_eq!(read(&mut executor, EVM_STACK_REGION.end(), 96), [0; 96]);
            let (_, publisher) = trace(
                &mut executor,
                &program,
                entry,
                &[EXIT_PC],
                program.instruction_limit() - steps as u64,
            );
            assert!(publisher.iter().all(|pc| !body.contains(pc)));
            assert_eq!(
                publisher.len(),
                match route {
                    4 => 12,
                    3 => 7,
                    _ => 10,
                }
            );
            let (assembly, image) = program.clone().into_parts();
            let result = execute_verified_program(assembly, image, window, &stack, gas);
            match route {
                4 => assert_eq!(result.unwrap().guest_result().return_data(), &[0]),
                3 => assert_eq!(
                    result,
                    Err(OrchestratorError::MemoryCapacityExceeded {
                        requested_words: 3,
                        available_words: 2,
                    })
                ),
                _ => assert_eq!(result.unwrap().guest_result().exception_code(), 3),
            }
        }
    }
}

#[test]
fn return_mixed_routes_preserve_bounds_prior_effects_and_exact_counts() {
    let code = [0x60, 7, 0x60, 4, 0x03, 0x60, 1, 0x01, 0x50, 0x52, 0xf3];
    let program = compile_evm_bytecode(&code).unwrap();
    for (length, offset, gas, reason, active, return_steps) in [
        (0, U256::MAX, 100, Some(GuestSuccessReason::Return), 22, 13),
        (
            1,
            U256::from(703),
            100,
            Some(GuestSuccessReason::Return),
            22,
            41,
        ),
        (
            1,
            U256::from(704),
            90,
            Some(GuestSuccessReason::Return),
            23,
            64,
        ),
        (1, U256::from(704), 89, None, 22, 55),
    ] {
        let stack = [U256::from(length), offset, U256::from(42), U256::from(672)];
        let mut executor = seeded(&program, &stack, gas);
        let pcs = program.termination_entry_pcs();
        let (entry, body) = trace(
            &mut executor,
            &program,
            ENTRY_PC,
            pcs,
            program.instruction_limit(),
        );
        assert_eq!(body.len(), 287 + return_steps);
        let expected_byte = u8::from(offset == U256::from(703)) * 42;
        assert_eq!(metadata(&mut executor, 0x38), active);
        assert_eq!(
            read(&mut executor, EVM_STACK_REGION.end() + 703, 2),
            [42, 0]
        );
        if reason.is_none() {
            assert_eq!(metadata(&mut executor, 0x20), 3);
            check_stack(&mut executor, &stack[..2]);
        }
        let (sentinel, publisher) = trace(
            &mut executor,
            &program,
            entry,
            &[EXIT_PC],
            program.instruction_limit() - body.len() as u64,
        );
        assert!(publisher.iter().all(|pc| !body.contains(pc)));
        let route = if reason.is_some() {
            GuestTerminalRoute::Return
        } else {
            GuestTerminalRoute::Exception(3)
        };
        let report = crate::rv64::executor::ExecutionReport {
            exit_pc: sentinel,
            executed_instructions: publisher.len() as u64,
        };
        let guest = read_verified_guest_result(
            &mut executor,
            &report,
            gas,
            route,
            FrameMemoryPartition::new(0, None).unwrap(),
            &FrameInputs::default(),
        )
        .unwrap();
        drop(executor);
        assert_eq!(guest.success_reason(), reason);
        assert_eq!(publisher.len(), if reason.is_some() { 12 } else { 10 });
        if reason.is_some() && length > 0 {
            assert_eq!(guest.return_data(), &[expected_byte]);
        } else {
            assert!(guest.return_data().is_empty());
        }
        println!(
            "mixed length={length} offset={offset} gas={gas} active={active} body={} publisher={}",
            body.len(),
            publisher.len()
        );
    }
}

#[test]
fn combined_arithmetic_memory_dataflow_and_capacity_routes() {
    // ADD computes the stored value 42 and SUB computes the offset 1.
    // RETURN extends the two-word store extent to three words.
    let code = [
        0x60, 35, 0x60, 7, 0x01, 0x60, 1, 0x60, 2, 0x03, 0x52, 0x60, 65, 0x5f, 0xf3,
    ];
    let mut expected_memory = [0; 96];
    expected_memory[32] = 42;
    // The prefix executes six pushes (17 steps each), two arithmetic
    // occurrences (49 each), and a growing MSTORE (7 charge steps
    // plus post-charge sites 0..=40 and 42..=121).
    let prefix_steps = 6 * 17 + 2 * 49 + 128;
    let program = compile_evm_bytecode(&code).unwrap();
    let pcs = program.termination_entry_pcs();
    for (window, gas, route, return_steps, publisher_steps, active) in [
        (UNASSIGNED_REGION.size(), 35, 5, 64, 12, 3),
        (UNASSIGNED_REGION.size(), 34, 3, 55, 10, 2),
        (64, 35, 4, 58, 7, 2),
        (65, 35, 4, 58, 7, 2),
    ] {
        let mut executor = seeded_for_window(&program, &[], gas, window);
        let (entry, body) = trace(
            &mut executor,
            &program,
            ENTRY_PC,
            pcs,
            program.instruction_limit(),
        );
        assert_eq!(entry, pcs[route]);
        assert_eq!(body.len(), prefix_steps + return_steps);
        assert_eq!(metadata(&mut executor, 0x38), active);
        assert_eq!(
            read(&mut executor, EVM_STACK_REGION.end(), expected_memory.len()),
            expected_memory
        );
        let (expected_stack, live_gas) = if route == 5 {
            (vec![], 0)
        } else {
            (vec![U256::from(65), U256::ZERO], gas - 32)
        };
        check_stack(&mut executor, &expected_stack);
        assert_eq!(metadata(&mut executor, 0x20), live_gas);
        let (sentinel, publisher) = trace(
            &mut executor,
            &program,
            entry,
            &[EXIT_PC],
            program.instruction_limit() - body.len() as u64,
        );
        assert_eq!(sentinel, EXIT_PC);
        assert_eq!(publisher.len(), publisher_steps);
        assert!(publisher.iter().all(|pc| !body.contains(pc)));
        assert!(body.len() + publisher.len() <= program.instruction_limit() as usize);
        assert_eq!(
            metadata(&mut executor, 0x30),
            if route == 4 { (1 << 63) | 3 } else { 0 }
        );
        assert_eq!(
            metadata(&mut executor, 0x20),
            if route == 4 { 3 } else { 0 }
        );
        assert_eq!(
            metadata(&mut executor, 0),
            match route {
                5 => 1,
                3 => 2,
                _ => 0,
            }
        );
        assert_eq!(metadata(&mut executor, 0x38), active);
        drop(executor);

        let (assembly, image) = program.clone().into_parts();
        let result = execute_verified_program(assembly, image, window, &[], gas);
        if route == 4 {
            assert_eq!(
                result,
                Err(OrchestratorError::MemoryCapacityExceeded {
                    requested_words: 3,
                    available_words: 2,
                })
            );
        } else {
            let result = result.unwrap();
            let guest = result.guest_result();
            assert_eq!(guest.stack(), expected_stack);
            assert_eq!(guest.remaining_gas(), 0);
            assert_eq!(
                guest.success_reason(),
                (route == 5).then_some(GuestSuccessReason::Return)
            );
            assert_eq!(guest.exception_code(), if route == 3 { 3 } else { 0 });
            assert_eq!(
                guest.return_data(),
                if route == 5 {
                    &expected_memory[..65]
                } else {
                    &[]
                }
            );
            assert_eq!(
                result.instruction_metrics().opcode_body(),
                body.len() as u64
            );
            assert_eq!(
                result.instruction_metrics().guest_termination(),
                publisher.len() as u64
            );
        }
        println!(
            "combined window={window} gas={gas} active_words={active} route={route} body={} publisher={}",
            body.len(),
            publisher.len()
        );
    }
}

#[test]
fn return_underflow_checks_depth_before_operand_loads() {
    let program = compile_evm_bytecode(RETURN).unwrap();
    for stack in [vec![], vec![U256::MAX]] {
        let mut executor = seeded(&program, &stack, 0);
        let pcs = program.termination_entry_pcs();
        let (entry, body) = trace(
            &mut executor,
            &program,
            ENTRY_PC,
            pcs,
            program.instruction_limit(),
        );
        assert_eq!(body, [ENTRY_PC, ENTRY_PC + 4, ENTRY_PC + 264]);
        assert_eq!(entry, pcs[1]);
        check_stack(&mut executor, &stack);
        let (sentinel, publisher) = trace(
            &mut executor,
            &program,
            entry,
            &[EXIT_PC],
            program.instruction_limit() - 3,
        );
        assert_eq!(sentinel, EXIT_PC);
        assert_eq!(publisher.len(), 10);
        assert!(publisher.iter().all(|pc| !body.contains(pc)));
        let result = execute_guest_evm_bytecode_with_initial_stack(RETURN, &stack, 0).unwrap();
        assert_eq!(
            result.guest_result().status(),
            GuestExecutionStatus::GuestException
        );
        assert_eq!(result.guest_result().exception_code(), 2);
        assert!(result.guest_result().success_reason().is_none());
    }
}

#[test]
fn return_fault_and_cutoff_after_publication_are_executor_errors() {
    let program = compile_evm_bytecode(RETURN).unwrap();
    let pcs = program.termination_entry_pcs();
    for (instruction, budget_error) in [(0x0000_006f_u32, true), (EBREAK, false)] {
        let mut bytes = program.machine_code().to_vec();
        bytes
            .last_chunk_mut::<4>()
            .unwrap()
            .copy_from_slice(&instruction.to_le_bytes());
        let result = execute_program(
            String::new(),
            bytes,
            PublisherStops {
                entries: pcs,
                resource_pc: Some(pcs[3]),
                terminal_routes: None,
                partition: FrameMemoryPartition::new(0, None).unwrap(),
            },
            &[U256::ZERO, U256::ZERO],
            0,
        );
        if budget_error {
            assert!(matches!(
                result,
                Err(OrchestratorError::Executor(
                    ExecutorError::InstructionLimitExceeded { .. }
                ))
            ));
        } else {
            assert!(matches!(
                result,
                Err(OrchestratorError::Executor(ExecutorError::ExecutionFault {
                    executed_instructions: 11,
                    ..
                }))
            ));
        }
    }
}

#[test]
fn return_verified_reader_checks_observed_route_and_sentinel() {
    let program = compile_evm_bytecode(RETURN).unwrap();
    let mut executor = seeded(&program, &[U256::ZERO, U256::MAX], 0);
    let body = executor
        .execute_until(
            ENTRY_PC,
            program.termination_entry_pcs(),
            program.instruction_limit(),
        )
        .unwrap();
    let terminal = executor
        .execute(
            body.exit_pc,
            EXIT_PC,
            program.instruction_limit() - body.executed_instructions,
        )
        .unwrap();
    let two_word_partition = FrameMemoryPartition::new(0, Some(64)).unwrap();
    assert!(matches!(
        read_verified_guest_result(
            &mut executor,
            &terminal,
            0,
            GuestTerminalRoute::Stop,
            two_word_partition,
            &FrameInputs::default(),
        ),
        Err(GuestResultError::Metadata(
            GuestMetadataError::InvalidReturnPublication { .. }
        ))
    ));
    assert_eq!(
        read_guest_result(&mut executor, &terminal, 0),
        Err(GuestResultError::Metadata(
            GuestMetadataError::UnboundSuccessReason(2)
        ))
    );
    let wrong = crate::rv64::executor::ExecutionReport {
        exit_pc: EXIT_PC - 4,
        ..terminal
    };
    assert_eq!(
        read_verified_guest_result(
            &mut executor,
            &wrong,
            0,
            GuestTerminalRoute::Return,
            two_word_partition,
            &FrameInputs::default(),
        ),
        Err(GuestResultError::Metadata(
            GuestMetadataError::ExitBoundaryNotVerified
        ))
    );
}

#[test]
fn return_reads_page_and_window_edges_from_fresh_verified_frames() {
    let written = execute_guest_evm_bytecode_with_initial_stack(
        &[0x52, 0xf3],
        &[U256::from(3), U256::from(4095), U256::MAX, U256::from(4096)],
        u64::MAX,
    )
    .unwrap();
    assert_eq!(written.guest_result().return_data(), &[0, 255, 255]);

    let fresh = execute_guest_evm_bytecode_with_initial_stack(
        RETURN,
        &[U256::from(3), U256::from(4095)],
        u64::MAX,
    )
    .unwrap();
    assert_eq!(fresh.guest_result().return_data(), &[0; 3]);

    let last = UNASSIGNED_REGION.size() - 1;
    let end = execute_guest_evm_bytecode_with_initial_stack(
        &[0x52, 0xf3],
        &[
            U256::from(1),
            U256::from(last),
            U256::MAX,
            U256::from(last - 31),
        ],
        u64::MAX,
    )
    .unwrap();
    assert_eq!(end.guest_result().return_data(), &[255]);
}

#[test]
fn combined_indexed_stack_memory_capacity_and_oog() {
    let code = [
        0x60, 35, 0x60, 7, 0x90, 0x81, 0x01, 0x60, 2, 0x60, 1, 0x90, 0x03, 0x52, 0x60, 65, 0x5f,
        0xf3,
    ];
    let mut expected_memory = [0; 64];
    expected_memory[32] = 42;
    let stack = [U256::from(7), U256::from(65), U256::ZERO];
    let prefix_steps = 6 * 17 + 2 * 49 + 128 + 2 * 26 + 22;
    let program = compile_evm_bytecode(&code).unwrap();
    let pcs = program.termination_entry_pcs();
    for window in [64, 65] {
        for (gas, route, return_steps, publisher_steps, live, marker) in
            [(43, 3, 55, 10, 2, 0), (44, 4, 58, 7, 3, (1 << 63) | 3)]
        {
            let mut executor = seeded_for_window(&program, &[], gas, window);
            let (entry, body) = trace(
                &mut executor,
                &program,
                ENTRY_PC,
                pcs,
                program.instruction_limit(),
            );
            assert_eq!(entry, pcs[route]);
            assert_eq!(body.len(), prefix_steps + return_steps);
            check_stack(&mut executor, &stack);
            assert_eq!(metadata(&mut executor, 0x20), live);
            assert_eq!(metadata(&mut executor, 0x38), 2);
            assert_eq!(
                read(&mut executor, EVM_STACK_REGION.end(), 64),
                expected_memory
            );
            let (sentinel, publisher) = trace(
                &mut executor,
                &program,
                entry,
                &[EXIT_PC],
                program.instruction_limit() - body.len() as u64,
            );
            assert_eq!(sentinel, EXIT_PC);
            assert_eq!(publisher.len(), publisher_steps);
            assert!(publisher.iter().all(|pc| !body.contains(pc)));
            check_stack(&mut executor, &stack);
            assert_eq!(metadata(&mut executor, 0x30), marker);
            assert_eq!(metadata(&mut executor, 0x38), 2);
            assert_eq!(
                metadata(&mut executor, 0x20),
                if route == 4 { 3 } else { 0 }
            );
            assert_eq!(metadata(&mut executor, 0), if route == 4 { 0 } else { 2 });
            assert_eq!(
                read(&mut executor, EVM_STACK_REGION.end(), 64),
                expected_memory
            );
            drop(executor);
            let (assembly, image) = program.clone().into_parts();
            let result = execute_verified_program(assembly, image, window, &[], gas);
            if route == 4 {
                assert_eq!(
                    result,
                    Err(OrchestratorError::MemoryCapacityExceeded {
                        requested_words: 3,
                        available_words: 2
                    })
                );
            } else {
                let result = result.unwrap();
                assert_eq!(result.guest_result().stack(), stack);
                assert_eq!(result.guest_result().exception_code(), 3);
                assert_eq!(result.guest_result().remaining_gas(), 0);
                assert_eq!(
                    result.instruction_metrics().opcode_body(),
                    body.len() as u64
                );
                assert_eq!(
                    result.instruction_metrics().guest_termination(),
                    publisher.len() as u64
                );
            }
            println!("indexed combined window={window} gas={gas} route={route} active_words=2 body={} publisher={} live={live} marker={marker:#x}", body.len(), publisher.len());
        }
    }
}

#[test]
fn combined_word_physical_pc_and_publication_routes() {
    // Same memory-producing prefix as the independent Cancun differential.
    let prefix = "60076007600290018060010310151980176001166001146002115f127f0102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f201760411b60011c819060015250";
    let mut expected_memory = [0; 96];
    expected_memory[1..33].copy_from_slice(
        &alloy_primitives::hex::decode(
            "090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f210000000000000000",
        )
        .unwrap(),
    );
    let canonical = UNASSIGNED_REGION.size();
    // The store/POP prefix is 930 steps. GAS adds 17, the two RETURN
    // arguments add 17+17, and RETURN takes 64/55/58 by route.
    // Faulting shifts add six or ten steps to the store/POP prefix.
    for (
        suffix,
        window,
        gas,
        publisher_index,
        body_steps,
        publisher_steps,
        active,
        live,
        stack,
        marker,
    ) in [
        (
            "5a60415ff3",
            canonical,
            110,
            5,
            1045,
            12,
            3,
            0,
            &[7, 8][..],
            0,
        ),
        (
            "5a60415ff3",
            canonical,
            109,
            3,
            1036,
            10,
            2,
            2,
            &[7, 7, 65, 0][..],
            0,
        ),
        (
            "5a60415ff3",
            64,
            110,
            4,
            1039,
            7,
            2,
            3,
            &[7, 8, 65, 0][..],
            (1 << 63) | 3,
        ),
        (
            "5a60415ff3",
            65,
            109,
            3,
            1036,
            10,
            2,
            2,
            &[7, 7, 65, 0][..],
            0,
        ),
        ("5a", canonical, 102, 0, 947, 9, 2, 0, &[7, 0][..], 0),
        ("5a00", canonical, 102, 0, 948, 9, 2, 0, &[7, 0][..], 0),
        ("1b", canonical, 102, 3, 936, 10, 2, 2, &[7][..], 0),
        ("1c", canonical, 103, 1, 940, 10, 2, 0, &[7][..], 0),
    ] {
        let code = alloy_primitives::hex::decode(format!("{prefix}{suffix}")).unwrap();
        let program = compile_evm_bytecode(&code).unwrap();
        let pcs = program.termination_entry_pcs();
        let mut executor = seeded_for_window(&program, &[], gas, window);
        let (entry, body) = trace(
            &mut executor,
            &program,
            ENTRY_PC,
            pcs,
            program.instruction_limit(),
        );
        assert_eq!(entry, pcs[publisher_index]);
        assert_eq!(body.len(), body_steps);
        let stack: Vec<_> = stack.iter().copied().map(U256::from).collect();
        check_stack(&mut executor, &stack);
        assert_eq!(metadata(&mut executor, 0x20), live);
        assert_eq!(metadata(&mut executor, 0x38), active);
        assert_eq!(
            read(&mut executor, EVM_STACK_REGION.end(), 96),
            expected_memory
        );
        let (sentinel, publisher) = trace(
            &mut executor,
            &program,
            entry,
            &[EXIT_PC],
            program.instruction_limit() - body.len() as u64,
        );
        assert_eq!(sentinel, EXIT_PC);
        assert_eq!(publisher.len(), publisher_steps);
        assert!(publisher.iter().all(|pc| !body.contains(pc)));
        check_stack(&mut executor, &stack);
        assert_eq!(metadata(&mut executor, 0x38), active);
        assert_eq!(metadata(&mut executor, 0x30), marker);
        assert_eq!(
            metadata(&mut executor, 0x20),
            if publisher_index == 4 { live } else { 0 }
        );
        assert_eq!(
            metadata(&mut executor, 0),
            match publisher_index {
                0 | 5 => 1,
                4 => 0,
                _ => 2,
            }
        );
        assert_eq!(
            metadata(&mut executor, 0x50),
            if publisher_index == 5 { 65 } else { 0 }
        );
        assert_eq!(
            read(&mut executor, EVM_STACK_REGION.end(), 96),
            expected_memory
        );
        drop(executor);
        let (assembly, image) = program.clone().into_parts();
        let result = execute_verified_program(assembly, image, window, &[], gas);
        if publisher_index == 4 {
            assert_eq!(
                result,
                Err(OrchestratorError::MemoryCapacityExceeded {
                    requested_words: 3,
                    available_words: 2
                })
            );
        } else {
            let result = result.unwrap();
            let guest = result.guest_result();
            assert_eq!(guest.stack(), stack);
            assert_eq!(guest.remaining_gas(), 0);
            assert_eq!(
                guest.exception_code(),
                match publisher_index {
                    1 => 2,
                    3 => 3,
                    _ => 0,
                }
            );
            assert_eq!(
                guest.return_data(),
                if publisher_index == 5 {
                    &expected_memory[..65]
                } else {
                    &[]
                }
            );
            assert_eq!(
                result.instruction_metrics().opcode_body(),
                body.len() as u64
            );
            assert_eq!(
                result.instruction_metrics().guest_termination(),
                publisher.len() as u64
            );
        }
        println!("combined word suffix={suffix} window={window} gas={gas} route={publisher_index} body={body_steps} publisher={publisher_steps} active={active} live={live} marker={marker:#x}");
    }
}
