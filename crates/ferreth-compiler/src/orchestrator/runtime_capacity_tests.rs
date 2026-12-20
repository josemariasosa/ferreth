use super::mstore_tests::{check_stack, integer_cost, metadata, read, trace};
use super::*;
use crate::rv64::{
    guest::{
        encode_frame_inputs_record, initialize_guest_frame_state_with_capacity,
        GuestExecutionStatus, GuestMetadataError, GuestSuccessReason,
        GUEST_METADATA_AVAILABLE_MEMORY_WORDS_OFFSET, GUEST_METADATA_CALLER_OFFSET,
    },
    memory::{
        FrameMemoryPartition, MAX_AFFORDABLE_MEMORY_WORDS, METADATA_REGION, UNASSIGNED_REGION,
    },
    verify::{Fragment, VerifiedImage},
};
use alloy_primitives::Address;

const MEMORY_BASE: u64 = EVM_STACK_REGION.end();
const TAG: u64 = 1 << 63;

#[test]
fn mstore_mload_and_return_reuse_one_verified_image_across_varying_capacities() {
    let mstore = compile_evm_bytecode(&[0x52]).unwrap();
    let mload = compile_evm_bytecode(&[0x51]).unwrap();
    let evm_return = compile_evm_bytecode(&[0xf3]).unwrap();
    let inputs = FrameInputs::new(Address::repeat_byte(0x42), U256::from(99));
    let word = U256::from_be_bytes::<32>(std::array::from_fn(|i| i as u8 + 1));

    // Invalid windows exceeding the unassigned aperture are rejected before execution.
    for program in [&mstore, &mload, &evm_return] {
        assert_eq!(
            execute_compiled_program_with_memory_window(
                program,
                &[],
                &inputs,
                UNASSIGNED_REGION.size() + 1,
                u64::MAX,
            ),
            Err(OrchestratorError::Layout(
                LayoutError::EvmMemoryWindowTooLarge {
                    byte_len: UNASSIGNED_REGION.size() + 1,
                }
            ))
        );
        assert_eq!(
            execute_compiled_program_with_memory_window(program, &[], &inputs, u64::MAX, u64::MAX),
            Err(OrchestratorError::Layout(LayoutError::AddressOverflow {
                address: MEMORY_BASE,
                width: u64::MAX,
            }))
        );
    }

    // 1. Zero-word capacity (0 bytes and unaligned 31 bytes).
    for window in [0u64, 31] {
        // MSTORE at offset 0 needs 1 word (cost 3 static + 3 dynamic = 6).
        let oog = execute_compiled_program_with_memory_window(
            &mstore,
            &[word, U256::ZERO],
            &inputs,
            window,
            5,
        )
        .unwrap();
        assert_eq!(oog.guest_result().exception_code(), 3);
        assert_eq!(oog.guest_result().remaining_gas(), 0);
        assert_eq!(oog.guest_result().stack(), &[word, U256::ZERO]);

        assert_eq!(
            execute_compiled_program_with_memory_window(
                &mstore,
                &[word, U256::ZERO],
                &inputs,
                window,
                6,
            ),
            Err(OrchestratorError::MemoryCapacityExceeded {
                requested_words: 1,
                available_words: 0,
            })
        );

        // MLOAD at offset 0: unaffordable (gas 5) -> OOG; affordable (gas 6) -> capacity error.
        let oog =
            execute_compiled_program_with_memory_window(&mload, &[U256::ZERO], &inputs, window, 5)
                .unwrap();
        assert_eq!(oog.guest_result().exception_code(), 3);
        assert_eq!(oog.guest_result().stack(), &[U256::ZERO]);

        assert_eq!(
            execute_compiled_program_with_memory_window(&mload, &[U256::ZERO], &inputs, window, 6),
            Err(OrchestratorError::MemoryCapacityExceeded {
                requested_words: 1,
                available_words: 0,
            })
        );

        // Empty RETURN succeeds even at zero usable capacity and zero gas with max offset.
        let empty = execute_compiled_program_with_memory_window(
            &evm_return,
            &[U256::ZERO, U256::MAX],
            &inputs,
            window,
            0,
        )
        .unwrap();
        assert_eq!(
            empty.guest_result().success_reason(),
            Some(GuestSuccessReason::Return)
        );
        assert!(empty.guest_result().return_data().is_empty());
        assert_eq!(empty.guest_result().remaining_gas(), 0);

        // Nonempty RETURN (offset 0, length 1): gas 2 -> OOG; gas 3 -> capacity error.
        let oog = execute_compiled_program_with_memory_window(
            &evm_return,
            &[U256::ONE, U256::ZERO],
            &inputs,
            window,
            2,
        )
        .unwrap();
        assert_eq!(oog.guest_result().exception_code(), 3);
        assert_eq!(oog.guest_result().stack(), &[U256::ONE, U256::ZERO]);

        assert_eq!(
            execute_compiled_program_with_memory_window(
                &evm_return,
                &[U256::ONE, U256::ZERO],
                &inputs,
                window,
                3,
            ),
            Err(OrchestratorError::MemoryCapacityExceeded {
                requested_words: 1,
                available_words: 0,
            })
        );
    }

    // 2. Exact word boundaries across 1-word (32/63B), 2-word (64/65B), and 3-word (96B) windows.
    for (window, available_words) in [(32u64, 1u64), (63, 1), (64, 2), (65, 2), (96, 3)] {
        let fit_offset = U256::from((available_words - 1) * 32);
        let overrun_offset = U256::from((available_words - 1) * 32 + 1);
        let fit_cost = integer_cost(available_words) as u64;
        let overrun_cost = integer_cost(available_words + 1) as u64;

        // Exact fit succeeds for MSTORE, MLOAD, and RETURN using the same compiled images.
        let ok_mstore = execute_compiled_program_with_memory_window(
            &mstore,
            &[word, fit_offset],
            &inputs,
            window,
            fit_cost + 3,
        )
        .unwrap();
        assert_eq!(ok_mstore.guest_result().remaining_gas(), 0);
        assert_eq!(ok_mstore.machine_code(), mstore.machine_code());

        let ok_mload = execute_compiled_program_with_memory_window(
            &mload,
            &[fit_offset],
            &inputs,
            window,
            fit_cost + 3,
        )
        .unwrap();
        assert_eq!(ok_mload.guest_result().stack(), &[U256::ZERO]);
        assert_eq!(ok_mload.guest_result().remaining_gas(), 0);

        let ok_return = execute_compiled_program_with_memory_window(
            &evm_return,
            &[U256::from(32), fit_offset],
            &inputs,
            window,
            fit_cost,
        )
        .unwrap();
        assert_eq!(ok_return.guest_result().return_data(), &[0u8; 32]);
        assert_eq!(ok_return.guest_result().remaining_gas(), 0);

        // One byte beyond usable extent: unaffordable -> OOG; affordable -> MemoryCapacityExceeded.
        for (program, stack, static_cost) in [
            (&mstore, vec![word, overrun_offset], 3u64),
            (&mload, vec![overrun_offset], 3u64),
            (&evm_return, vec![U256::from(32), overrun_offset], 0u64),
        ] {
            let oog = execute_compiled_program_with_memory_window(
                program,
                &stack,
                &inputs,
                window,
                overrun_cost + static_cost - 1,
            )
            .unwrap();
            assert_eq!(oog.guest_result().exception_code(), 3);
            assert_eq!(oog.guest_result().remaining_gas(), 0);
            assert_eq!(oog.guest_result().stack(), stack.as_slice());

            assert_eq!(
                execute_compiled_program_with_memory_window(
                    program,
                    &stack,
                    &inputs,
                    window,
                    overrun_cost + static_cost,
                ),
                Err(OrchestratorError::MemoryCapacityExceeded {
                    requested_words: available_words + 1,
                    available_words,
                })
            );
        }
    }
}

#[test]
fn runtime_capacity_preserves_guest_state_and_immutable_metadata_on_all_routes() {
    // Store CALLER at offset 0 (1 word), then attempt MLOAD at offset 1 (needs 2 words).
    // Stack setup: [1] -> CALLER, PUSH0, MSTORE, MLOAD, STOP.
    let code = [0x33, 0x5f, 0x52, 0x51, 0x00];
    let program = compile_evm_bytecode(&code).unwrap();
    let entries = program.termination_entry_pcs();
    let inputs = FrameInputs::new(Address::repeat_byte(0xab), U256::from(12345));
    let mut expected_caller_bytes = [0u8; 32];
    expected_caller_bytes[12..].fill(0xab);

    // Gas accounting for CALLER(2) + PUSH0(2) + MSTORE(3+3) = 10, then MLOAD(3 static + 3 dynamic = 6).
    // At 1-word window (32 bytes):
    // - gas 12 -> MLOAD static OOG (post-MSTORE live gas = 2 < 3)
    // - gas 15 -> MLOAD dynamic OOG before capacity (post-static live gas = 2 < 3)
    // - gas 16 -> MLOAD affordable capacity error (post-static live gas = 3, needs 2 > 1 words)
    // At 2-word window (64 bytes):
    // - gas 16 -> succeeds, returns shifted caller word.
    for (window, gas, expected_route) in [
        (32u64, 12u64, 3usize), // OutOfGas (static)
        (32, 15, 3),            // OutOfGas (dynamic, before capacity)
        (32, 16, 4),            // Resource (MemoryCapacityExceeded)
        (64, 16, 0),            // Normal (STOP)
    ] {
        let available_words = window / 32;
        let partition = FrameMemoryPartition::new(0, Some(window)).unwrap();
        let expected_frame_block = encode_frame_inputs_record(&inputs, partition);
        let mut executor = RvemuExecutor::new().unwrap();
        executor.load_code(program.machine_code()).unwrap();
        executor
            .write_memory(EXIT_PC, &EBREAK.to_le_bytes())
            .unwrap();
        initialize_guest_frame_state_with_capacity(&mut executor, gas, &inputs, available_words)
            .unwrap();
        write_evm_word(&mut executor, 0, U256::ONE).unwrap();
        executor.write_register(
            IntegerRegister::EVM_STACK_NEXT_FREE,
            EVM_STACK_REGION.start() + 32,
        );

        let (entry, body) = trace(
            &mut executor,
            &program,
            ENTRY_PC,
            entries,
            program.instruction_limit(),
        );
        assert_eq!(entry, entries[expected_route]);
        let (_, terminal) = trace(
            &mut executor,
            &program,
            entry,
            &[EXIT_PC],
            program.instruction_limit() - body.len() as u64,
        );
        assert!(terminal.iter().all(|pc| !body.contains(pc)));

        // Immutable metadata block [0x58, 0xb0) (including +0xa8) is untouched on every route.
        assert_eq!(
            read(
                &mut executor,
                METADATA_REGION.start() + GUEST_METADATA_CALLER_OFFSET as u64,
                expected_frame_block.len(),
            ),
            expected_frame_block
        );
        // Prior MSTORE of CALLER at [0..32) is preserved across every failure and success route.
        assert_eq!(read(&mut executor, MEMORY_BASE, 32), expected_caller_bytes);

        match expected_route {
            4 => {
                assert_eq!(metadata(&mut executor, 0x00), 0); // RUNNING
                assert_eq!(metadata(&mut executor, 0x30), TAG | 2);
                assert_eq!(metadata(&mut executor, 0x38), 1); // active words preserved
                assert_eq!(metadata(&mut executor, 0x20), 3); // post-static live gas preserved
                check_stack(&mut executor, &[U256::ONE]);
            }
            3 => {
                assert_eq!(metadata(&mut executor, 0x00), 2); // GuestException
                assert_eq!(metadata(&mut executor, 0x08), 3); // OOG
                assert_eq!(metadata(&mut executor, 0x30), 0);
                assert_eq!(metadata(&mut executor, 0x38), 1);
                assert_eq!(metadata(&mut executor, 0x20), 0);
                check_stack(&mut executor, &[U256::ONE]);
            }
            0 => {
                assert_eq!(metadata(&mut executor, 0x00), 1); // Normal
                assert_eq!(metadata(&mut executor, 0x38), 2);
                assert_eq!(metadata(&mut executor, 0x20), 0);
            }
            _ => unreachable!(),
        }

        // Verify the public reusable-image orchestrator matches.
        let outcome = execute_compiled_program_with_memory_window(
            &program,
            &[U256::ONE],
            &inputs,
            window,
            gas,
        );
        match expected_route {
            4 => assert_eq!(
                outcome,
                Err(OrchestratorError::MemoryCapacityExceeded {
                    requested_words: 2,
                    available_words: 1,
                })
            ),
            3 => {
                let guest = outcome.unwrap().guest_result().clone();
                assert_eq!(guest.status(), GuestExecutionStatus::GuestException);
                assert_eq!(guest.exception_code(), 3);
                assert_eq!(guest.remaining_gas(), 0);
                assert_eq!(guest.stack(), &[U256::ONE]);
            }
            0 => {
                let guest = outcome.unwrap().guest_result().clone();
                assert_eq!(guest.status(), GuestExecutionStatus::Normal);
                assert_eq!(guest.remaining_gas(), 0);
                let mut shifted = [0u8; 32];
                shifted[11..31].fill(0xab);
                assert_eq!(guest.stack(), &[U256::from_be_bytes(shifted)]);
            }
            _ => unreachable!(),
        }
    }
}

/// Minimal hand-assembled image that reaches the orchestrator's resource
/// termination route with a well-formed marker (`TAG | 2` words requested).
/// When `tamper` is set, the body first overwrites `available_memory_words`
/// at `+0xa8`. A guest-controlled fault is otherwise unreachable through
/// verified images, so this exercises the host-side immutability check on the
/// resource route through `execute_program_with_frame_inputs`.
fn resource_route_image(tamper: bool) -> (Vec<u8>, u64) {
    const T1: u32 = 6;
    const T2: u32 = 7;
    const T3: u32 = 28;
    const T4: u32 = 29;
    let i = |op: u32, funct3: u32, rd: u32, rs1: u32, imm: u32| {
        ((imm & 0xfff) << 20) | (rs1 << 15) | (funct3 << 12) | (rd << 7) | op
    };
    let sd = |rs2: u32, rs1: u32, imm: u32| {
        (((imm >> 5) & 0x7f) << 25)
            | (rs2 << 20)
            | (rs1 << 15)
            | (3 << 12)
            | ((imm & 0x1f) << 7)
            | 0x23
    };
    let mut words = vec![
        i(0x13, 0, T1, 0, 1),                       // addi t1, zero, 1
        i(0x13, 1, T1, T1, 31),                     // slli t1, t1, 31
        (0x100 << 12) | (T3 << 7) | 0x37,           // lui t3, 0x100
        (T3 << 20) | (T1 << 15) | (T1 << 7) | 0x33, // add t1, t1, t3 (metadata base)
    ];
    if tamper {
        words.push(i(0x13, 0, T2, 0, 99)); // addi t2, zero, 99
        words.push(sd(
            T2,
            T1,
            GUEST_METADATA_AVAILABLE_MEMORY_WORDS_OFFSET as u32,
        ));
    }
    let publisher_index = words.len();
    words.extend([
        i(0x13, 0, T4, 0, 1),   // addi t4, zero, 1
        i(0x13, 1, T4, T4, 63), // slli t4, t4, 63
        i(0x13, 0, T4, T4, 2),  // addi t4, t4, 2
        sd(T4, T1, 0x30),       // sd t4, 0x30(t1): resource marker
    ]);
    let jal_pc = ENTRY_PC + words.len() as u64 * 4;
    let offset = u32::try_from(EXIT_PC - jal_pc).unwrap();
    words.push(
        (((offset >> 20) & 1) << 31)
            | (((offset >> 1) & 0x3ff) << 21)
            | (((offset >> 11) & 1) << 20)
            | (((offset >> 12) & 0xff) << 12)
            | 0x6f,
    );
    words.extend([0x0000_0013; 4]); // nop padding for the instruction budget
    let bytes = words.iter().flat_map(|word| word.to_le_bytes()).collect();
    (bytes, ENTRY_PC + publisher_index as u64 * 4)
}

#[test]
fn resource_route_validates_frame_input_immutability_through_the_orchestrator() {
    let inputs = FrameInputs::new(Address::repeat_byte(0xab), U256::from(12345));
    let run = |tamper| {
        let (bytes, resource_pc) = resource_route_image(tamper);
        let entries = [resource_pc];
        let routes = [None];
        execute_program_with_frame_inputs(
            String::new(),
            bytes,
            PublisherStops {
                entries: &entries,
                terminal_routes: Some(&routes),
                resource_pc: Some(resource_pc),
                partition: FrameMemoryPartition::new(0, Some(32)).unwrap(),
            },
            &[],
            &inputs,
            100,
        )
    };

    // Control: untouched metadata reports the typed host capacity failure.
    assert_eq!(
        run(false),
        Err(OrchestratorError::MemoryCapacityExceeded {
            requested_words: 2,
            available_words: 1,
        })
    );
    // A mutated +0xa8 on an otherwise valid resource record is rejected as a
    // metadata mutation, not reported as a capacity failure.
    assert_eq!(
        run(true),
        Err(OrchestratorError::GuestResult(
            GuestMetadataError::FrameInputsMutated.into()
        ))
    );
}

#[test]
fn runtime_capacity_preserves_full_u64_gas_domain_across_reused_images() {
    let words = MAX_AFFORDABLE_MEMORY_WORDS;
    let exact_expansion = u64::try_from(integer_cost(words)).unwrap();
    let max_offset = U256::from(words * 32 - 32);
    let over_offset = U256::from(words * 32 - 31);
    let mstore = compile_evm_bytecode(&[0x52]).unwrap();
    let mload = compile_evm_bytecode(&[0x51]).unwrap();
    let evm_return = compile_evm_bytecode(&[0xf3]).unwrap();
    let inputs = FrameInputs::default();

    for (window, available_words) in [
        (0u64, 0u64),
        (32, 1),
        (64, 2),
        (UNASSIGNED_REGION.size(), UNASSIGNED_REGION.size() / 32),
    ] {
        for (program, stack, over_stack, static_cost) in [
            (
                &mstore,
                vec![U256::MAX, max_offset],
                vec![U256::MAX, over_offset],
                3u64,
            ),
            (&mload, vec![max_offset], vec![over_offset], 3u64),
            (
                &evm_return,
                vec![U256::from(32), max_offset],
                vec![U256::from(32), over_offset],
                0u64,
            ),
        ] {
            // Exact affordable ceiling hits MemoryCapacityExceeded with the runtime window count.
            assert_eq!(
                execute_compiled_program_with_memory_window(
                    program,
                    &stack,
                    &inputs,
                    window,
                    exact_expansion + static_cost,
                ),
                Err(OrchestratorError::MemoryCapacityExceeded {
                    requested_words: words,
                    available_words,
                })
            );
            // One gas short is EVM OOG regardless of runtime window size.
            let oog = execute_compiled_program_with_memory_window(
                program,
                &stack,
                &inputs,
                window,
                exact_expansion + static_cost - 1,
            )
            .unwrap();
            assert_eq!(oog.guest_result().exception_code(), 3);
            assert_eq!(oog.guest_result().remaining_gas(), 0);
            assert_eq!(oog.guest_result().stack(), stack.as_slice());

            // Unaffordable range at u64::MAX budget is always EVM OOG (never wraps or hits resource).
            let over = execute_compiled_program_with_memory_window(
                program,
                &over_stack,
                &inputs,
                window,
                u64::MAX,
            )
            .unwrap();
            assert_eq!(over.guest_result().exception_code(), 3);
            assert_eq!(over.guest_result().stack(), over_stack.as_slice());
        }
    }
}

#[test]
fn memory_verifiers_reject_mutated_runtime_capacity_loads_and_metadata_writes() {
    for (opcode, fragment, capacity_word) in [
        (0x52u8, Fragment::Mstore, 8 + 42usize),
        (0x51u8, Fragment::Mload, 8 + 42usize),
        (0xf3u8, Fragment::Return, 56usize),
    ] {
        let program = compile_evm_bytecode(&[opcode]).unwrap();
        let bytes = program.machine_code();
        let entries = program.termination_entry_pcs();
        let verify =
            |mutant: Vec<u8>| VerifiedImage::new(mutant, [fragment].into_iter(), entries.to_vec());
        assert!(verify(bytes.to_vec()).is_ok());

        let orig = u32::from_le_bytes(
            bytes[capacity_word * 4..capacity_word * 4 + 4]
                .try_into()
                .unwrap(),
        );
        // Confirm the targeted word is `ld t2, 168(t1)` (`0x0a83_3383`).
        assert_eq!(orig, 0x0a83_3383, "opcode 0x{opcode:02x}");

        // 1. Wrong metadata offset (`0xa0` calldata_base instead of `0xa8`).
        let mut wrong_offset = bytes.to_vec();
        wrong_offset[capacity_word * 4..capacity_word * 4 + 4]
            .copy_from_slice(&0x0a03_3383_u32.to_le_bytes());
        assert!(verify(wrong_offset).is_err());

        // 2. Replace `ld t2, 168(t1)` with hardcoded immediate `addi t2, zero, 1024`.
        let mut hardcoded_const = bytes.to_vec();
        hardcoded_const[capacity_word * 4..capacity_word * 4 + 4]
            .copy_from_slice(&0x4000_0393_u32.to_le_bytes());
        assert!(verify(hardcoded_const).is_err());

        // 3. Replace `ld t2, 168(t1)` with `sd t2, 168(t1)` (mutates immutable metadata).
        let mut metadata_store = bytes.to_vec();
        let bad_sd: u32 =
            ((168u32 >> 5) << 25) | (7 << 20) | (6 << 15) | (3 << 12) | ((168u32 & 31) << 7) | 0x23;
        metadata_store[capacity_word * 4..capacity_word * 4 + 4]
            .copy_from_slice(&bad_sd.to_le_bytes());
        assert!(verify(metadata_store).is_err());

        // 4. Flip capacity branch polarity (`bltu t2, a1` -> `bgeu t2, a1`).
        let mut flipped_branch = bytes.to_vec();
        let branch_word = capacity_word + 1;
        let orig_branch = u32::from_le_bytes(
            flipped_branch[branch_word * 4..branch_word * 4 + 4]
                .try_into()
                .unwrap(),
        );
        flipped_branch[branch_word * 4..branch_word * 4 + 4]
            .copy_from_slice(&(orig_branch ^ (1 << 12)).to_le_bytes());
        assert!(verify(flipped_branch).is_err());
    }
}
