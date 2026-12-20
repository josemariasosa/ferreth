use super::*;
use crate::rv64::{
    executor::ExecutionReport,
    guest::{
        initialize_guest_frame_state_with_capacity, initialize_guest_state, read_evm_word,
        GuestMetadataError,
    },
    memory::{MAX_AFFORDABLE_MEMORY_WORDS, METADATA_REGION},
};
use asm_rs::{assemble, Arch};
use std::collections::HashSet;

const MEMORY_BASE: u64 = EVM_STACK_REGION.end();
const MSTORE: &[u8] = &[0x52];
const TAG: u64 = 1 << 63;

pub(super) fn seeded(program: &CompiledRv64Program, stack: &[U256], gas: u64) -> RvemuExecutor {
    seeded_for_window(program, stack, gas, UNASSIGNED_REGION.size())
}

pub(super) fn seeded_for_window(
    program: &CompiledRv64Program,
    stack: &[U256],
    gas: u64,
    window_bytes: u64,
) -> RvemuExecutor {
    let mut executor = RvemuExecutor::new().unwrap();
    executor.load_code(program.machine_code()).unwrap();
    executor
        .write_memory(EXIT_PC, &EBREAK.to_le_bytes())
        .unwrap();
    if window_bytes == UNASSIGNED_REGION.size() {
        initialize_guest_state(&mut executor, gas).unwrap();
    } else {
        initialize_guest_frame_state_with_capacity(
            &mut executor,
            gas,
            &FrameInputs::default(),
            window_bytes / 32,
        )
        .unwrap();
    }
    for (slot, &word) in stack.iter().enumerate() {
        write_evm_word(&mut executor, slot, word).unwrap();
    }
    executor.write_register(
        IntegerRegister::EVM_STACK_NEXT_FREE,
        EVM_STACK_REGION.start() + 32 * stack.len() as u64,
    );
    executor
}

pub(super) fn read(executor: &mut RvemuExecutor, address: u64, len: usize) -> Vec<u8> {
    let mut bytes = vec![0; len];
    executor.read_memory(address, &mut bytes).unwrap();
    bytes
}

pub(super) fn metadata(executor: &mut RvemuExecutor, offset: u64) -> u64 {
    u64::from_le_bytes(
        read(executor, METADATA_REGION.start() + offset, 8)
            .try_into()
            .unwrap(),
    )
}

pub(super) fn trace(
    executor: &mut RvemuExecutor,
    program: &CompiledRv64Program,
    entry: u64,
    stops: &[u64],
    limit: u64,
) -> (u64, Vec<u64>) {
    let mut pc = entry;
    let mut visited = HashSet::new();
    let mut trace = Vec::new();
    let addresses: Vec<_> = (0..program.instruction_limit())
        .map(|index| ENTRY_PC + index * 4)
        .chain([EXIT_PC])
        .collect();
    while !stops.contains(&pc) {
        assert!(addresses.contains(&pc) && trace.len() < limit as usize);
        assert!(visited.insert(pc), "repeated {pc:#x}");
        trace.push(pc);
        let step_stops: Vec<_> = addresses
            .iter()
            .copied()
            .filter(|&candidate| candidate != pc)
            .collect();
        let report = executor.execute_until(pc, &step_stops, 1).unwrap();
        assert_eq!(report.executed_instructions, 1);
        pc = report.exit_pc;
    }
    (pc, trace)
}

pub(super) fn check_stack(executor: &mut RvemuExecutor, stack: &[U256]) {
    assert_eq!(
        executor.read_register(IntegerRegister::EVM_STACK_NEXT_FREE),
        EVM_STACK_REGION.start() + stack.len() as u64 * 32,
    );
    for (slot, &word) in stack.iter().enumerate() {
        assert_eq!(read_evm_word(executor, slot).unwrap(), word);
    }
}

#[test]
fn mstore_crossed_preflight_paths_preserve_inputs_and_prior_effects() {
    let program = compile_evm_bytecode(MSTORE).unwrap();
    let entries = program.termination_entry_pcs();
    let malformed = U256::from(1) << 64;
    let value = U256::MAX;
    for (stack, gas, publisher, loads, residual, steps) in [
        (vec![], 2, entries[2], 0, 2, 6),
        (vec![], 3, entries[1], 0, 0, 10),
        (vec![malformed], 2, entries[2], 0, 2, 6),
        (vec![malformed], 3, entries[1], 0, 0, 10),
        (vec![value, malformed], 2, entries[2], 0, 2, 6),
        (vec![value, malformed], 3, entries[2], 3, 0, 16),
    ] {
        let mut executor = seeded(&program, &stack, gas);
        let sp = IntegerRegister::STACK_POINTER;
        let ra = IntegerRegister::RETURN_ADDRESS;
        executor.write_register(sp, 0xbfff_ffc0);
        executor.write_register(ra, 0x8000_1234);
        let before = read(&mut executor, EVM_STACK_REGION.start(), 96);
        let (actual, body) = trace(
            &mut executor,
            &program,
            ENTRY_PC,
            entries,
            program.instruction_limit(),
        );
        assert_eq!(actual, publisher);
        assert_eq!(body.len(), steps);
        let words = body.iter().map(|pc| {
            let index = ((pc - ENTRY_PC) / 4) as usize;
            u32::from_le_bytes(program.machine_code().as_chunks::<4>().0[index])
        });
        let mut operand_reads = 0;
        let mut static_debits = 0;
        for word in words {
            let opcode = word & 0x7f;
            let base = (word >> 15) & 31;
            if opcode == 0x03 && base == 9 {
                operand_reads += 1;
            }
            if opcode == 0x23 {
                assert_eq!(word, 0x0253_3023, "unexpected preflight store");
                static_debits += 1;
            }
        }
        assert_eq!(operand_reads, loads);
        assert_eq!(static_debits, usize::from(gas >= 3));
        assert_eq!(metadata(&mut executor, 0x20), residual);
        assert_eq!(metadata(&mut executor, 0x38), 0);
        assert_eq!(metadata(&mut executor, 0x30), 0);
        assert_eq!(read(&mut executor, MEMORY_BASE, 96), [0; 96]);
        assert_eq!(read(&mut executor, EVM_STACK_REGION.start(), 96), before);
        check_stack(&mut executor, &stack);
        assert_eq!(executor.read_register(sp), 0xbfff_ffc0);
        assert_eq!(executor.read_register(ra), 0x8000_1234);
        assert_eq!(
            executor.read_register(IntegerRegister::EVM_STACK_BASE),
            EVM_STACK_REGION.start()
        );
        let (_, terminal) = trace(
            &mut executor,
            &program,
            actual,
            &[EXIT_PC],
            program.instruction_limit() - body.len() as u64,
        );
        assert_eq!(terminal.len(), 10);
        assert!(terminal.iter().all(|pc| !body.contains(pc)));
        assert_eq!(metadata(&mut executor, 0x20), 0);
    }
}

#[test]
fn mstore_capacity_preflight_comes_after_affordability_with_prior_memory() {
    let value = U256::from_be_bytes::<32>(std::array::from_fn(|i| i as u8 + 1));
    let stack = [U256::MAX, U256::from(33), value, U256::from(1)];
    let mut expected = [0; 96];
    expected[1..33].copy_from_slice(&value.to_be_bytes::<32>());
    // Compile once and reuse the exact verified image across both windows.
    let program = compile_evm_bytecode(&[0x52, 0x52]).unwrap();
    let entries = program.termination_entry_pcs();
    let exact = compile_evm_bytecode(MSTORE).unwrap();
    for window in [64, 65] {
        for (gas, index, residual, terminal_steps) in [(14, 2, 2, 10), (15, 3, 3, 7)] {
            let mut executor = seeded_for_window(&program, &stack, gas, window);
            let (entry, body) = trace(
                &mut executor,
                &program,
                ENTRY_PC,
                entries,
                program.instruction_limit(),
            );
            assert_eq!(entry, entries[index]);
            assert_eq!(body.len(), if index == 2 { 176 } else { 179 });
            check_stack(&mut executor, &stack[..2]);
            assert_eq!(metadata(&mut executor, 0x20), residual);
            assert_eq!(metadata(&mut executor, 0x38), 2);
            assert_eq!(metadata(&mut executor, 0xa8), 2);
            assert_eq!(read(&mut executor, MEMORY_BASE, expected.len()), expected);
            let (_, terminal) = trace(
                &mut executor,
                &program,
                entry,
                &[EXIT_PC],
                program.instruction_limit() - body.len() as u64,
            );
            assert_eq!(terminal.len(), terminal_steps);
            assert!(terminal.iter().all(|pc| !body.contains(pc)));
            if index == 3 {
                assert_eq!(metadata(&mut executor, 0), 0);
                assert_eq!(metadata(&mut executor, 0x30), TAG | 3);
                assert_eq!(metadata(&mut executor, 0x20), residual);
            } else {
                assert_eq!(metadata(&mut executor, 0), 2);
                assert_eq!(metadata(&mut executor, 0x30), 0);
                assert_eq!(metadata(&mut executor, 0x20), 0);
            }
            let (assembly, image) = program.clone().into_parts();
            let result = execute_verified_program(assembly, image, window, &stack, gas);
            if index == 3 {
                assert_eq!(
                    result,
                    Err(OrchestratorError::MemoryCapacityExceeded {
                        requested_words: 3,
                        available_words: 2,
                    })
                );
            } else {
                assert_eq!(result.unwrap().guest_result().stack(), &stack[..2]);
            }
        }

        let (assembly, image) = exact.clone().into_parts();
        let end_stack = [value, U256::from(32)];
        assert_eq!(
            execute_verified_program(assembly, image, window, &end_stack, 9)
                .unwrap()
                .guest_result()
                .remaining_gas(),
            0,
        );
    }
}

pub(super) fn integer_cost(words: u64) -> u128 {
    let w = u128::from(words);
    3 * w + w * w / 512
}

#[test]
fn mstore_full_domain_range_and_arithmetic_boundaries() {
    let max_words = MAX_AFFORDABLE_MEMORY_WORDS;
    let max = u128::from(u64::MAX);
    assert!(integer_cost(max_words) + 3 <= max && max < integer_cost(max_words + 1));
    let t = 32 * max_words;
    let program = compile_evm_bytecode(MSTORE).unwrap();
    let entries = program.termination_entry_pcs();
    for (offset, publisher, target, reached_multiply) in [
        (t - 32, entries[3], max_words, true),
        (t - 31, entries[2], 0, false),
        (u64::MAX, entries[2], 0, false),
    ] {
        let stack = [U256::MAX, U256::from(offset)];
        let mut executor = seeded(&program, &stack, u64::MAX);
        let (entry, body) = trace(
            &mut executor,
            &program,
            ENTRY_PC,
            entries,
            program.instruction_limit(),
        );
        assert_eq!(entry, publisher, "offset {offset}");
        assert_eq!(body.contains(&(ENTRY_PC + 4 * (8 + 17))), reached_multiply);
        assert_eq!(body.contains(&(ENTRY_PC + 4 * (8 + 22))), reached_multiply);
        assert_eq!(body.contains(&(ENTRY_PC + 4 * (8 + 43))), reached_multiply);
        if reached_multiply {
            assert_eq!(
                executor.read_register(IntegerRegister::new(11).unwrap()),
                target
            );
        }
        check_stack(&mut executor, &stack);
        assert_eq!(metadata(&mut executor, 0x20), u64::MAX - 3);
        assert_eq!(metadata(&mut executor, 0x38), 0);
    }
    for words in [
        (1 << 32) - 1,
        1 << 32,
        (1 << 32) + 1,
        1 << 36,
        max_words - 1,
        max_words,
    ] {
        let stack = [U256::MAX, U256::from(words * 32 - 32)];
        let cost = u64::try_from(integer_cost(words)).unwrap();
        assert_eq!(
            execute_guest_evm_bytecode_with_initial_stack(MSTORE, &stack, cost + 2)
                .unwrap()
                .guest_result()
                .exception_code(),
            3,
        );
        assert_eq!(
            execute_guest_evm_bytecode_with_initial_stack(MSTORE, &stack, cost + 3),
            Err(OrchestratorError::MemoryCapacityExceeded {
                requested_words: words,
                available_words: UNASSIGNED_REGION.size() / 32,
            }),
        );
    }
    for words in [(1 << 36) - 769, 1 << 36] {
        let stack = [U256::ZERO, U256::from(words * 32 - 32)];
        for gas in [(1 << 63) - 1, 1 << 63, (1 << 63) + 1] {
            let result = execute_guest_evm_bytecode_with_initial_stack(MSTORE, &stack, gas);
            if u128::from(gas - 3) < integer_cost(words) {
                assert_eq!(result.unwrap().guest_result().exception_code(), 3);
            } else {
                assert_eq!(
                    result,
                    Err(OrchestratorError::MemoryCapacityExceeded {
                        requested_words: words,
                        available_words: UNASSIGNED_REGION.size() / 32,
                    })
                );
            }
        }
    }
    for offset in [
        U256::from(1) << 64,
        U256::from(1) << 128,
        U256::from(1) << 192,
        U256::MAX,
    ] {
        let stack = [U256::MAX, offset];
        let outcome =
            execute_guest_evm_bytecode_with_initial_stack(MSTORE, &stack, u64::MAX).unwrap();
        assert_eq!(outcome.guest_result().exception_code(), 3);
        assert_eq!(outcome.guest_result().stack(), stack);
    }
}

#[test]
fn mstore_pinned_multiply_and_byte_store_match_exact_oracle() {
    let image = assemble(
        "mul x12, x10, x11\nmulhu x13, x10, x11\nsb x12, 1(x14)\njalr zero, 0(x1)",
        Arch::Rv64,
    )
    .unwrap();
    let words: Vec<_> = image
        .as_chunks::<4>()
        .0
        .iter()
        .map(|w| u32::from_le_bytes(*w))
        .collect();
    assert_eq!(words, [0x02b5_0633, 0x02b5_36b3, 0x00c7_00a3, 0x0000_8067]);
    let mut executor = RvemuExecutor::new().unwrap();
    executor.load_code(&image).unwrap();
    let register = |index| IntegerRegister::new(index).unwrap();
    let mut cases = vec![
        (0, 0),
        (1 << 32, 1 << 32),
        (u64::MAX, u64::MAX),
        (1 << 63, 3),
    ];
    let mut seed = 10u64;
    for _ in 0..256 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let w = seed % (MAX_AFFORDABLE_MEMORY_WORDS + 1);
        cases.push((w, w));
    }
    for (a, b) in cases {
        executor.write_register(register(1), EXIT_PC);
        executor.write_register(register(10), a);
        executor.write_register(register(11), b);
        executor.write_register(register(14), MEMORY_BASE);
        assert_eq!(
            executor
                .execute(ENTRY_PC, EXIT_PC, 4)
                .unwrap()
                .executed_instructions,
            4
        );
        let exact = u128::from(a) * u128::from(b);
        assert_eq!(executor.read_register(register(12)), exact as u64);
        assert_eq!(executor.read_register(register(13)), (exact >> 64) as u64);
        assert_eq!(read(&mut executor, MEMORY_BASE, 3), [0, exact as u8, 0]);
    }
}

#[test]
fn mstore_resource_publication_rejects_inconsistent_records_and_incomplete_execution() {
    let program = compile_evm_bytecode(MSTORE).unwrap();
    let mut executor = seeded_for_window(&program, &[], 0, 64);
    let report = ExecutionReport {
        exit_pc: EXIT_PC,
        executed_instructions: 7,
    };
    for (status, marker, resource_route) in [
        (0, 0, true),
        (0, 3, true),
        (0, TAG | 3, false),
        (0, TAG | (1 << 62) | 3, true),
        (1, TAG | 3, true),
        (2, TAG | 3, true),
        (99, TAG | 3, true),
        (0, TAG | 2, true),
        (0, TAG | (MAX_AFFORDABLE_MEMORY_WORDS + 1), true),
    ] {
        executor
            .write_memory(METADATA_REGION.start(), &u64::to_le_bytes(status))
            .unwrap();
        executor
            .write_memory(METADATA_REGION.start() + 0x30, &marker.to_le_bytes())
            .unwrap();
        assert_eq!(
            read_resource_request(&report, resource_route, 2, |address, record| executor
                .read_memory(address, record)),
            Err(GuestResultError::Metadata(
                GuestMetadataError::InvalidResourcePublication {
                    status,
                    marker,
                    resource_route,
                }
            )),
        );
    }
    executor
        .write_memory(METADATA_REGION.start(), &[0; 8])
        .unwrap();
    executor
        .write_memory(METADATA_REGION.start() + 0x30, &(TAG | 3).to_le_bytes())
        .unwrap();
    assert_eq!(
        read_resource_request(&report, true, 2, |address, record| executor
            .read_memory(address, record)),
        Ok(Some(3))
    );
    assert_eq!(
        read_resource_request(
            &ExecutionReport {
                exit_pc: EXIT_PC - 4,
                ..report
            },
            true,
            2,
            |_, _| panic!("metadata read before sentinel"),
        ),
        Err(GuestResultError::Metadata(
            GuestMetadataError::ExitBoundaryNotVerified
        )),
    );
    let fault = ExecutorError::MemoryAccess {
        address: METADATA_REGION.start(),
        width: 56,
        description: "injected metadata read failure".to_owned(),
    };
    assert_eq!(
        read_resource_request(&report, true, 2, |_, record| {
            record[0x30..].copy_from_slice(&(TAG | 3).to_le_bytes());
            Err(fault.clone())
        }),
        Err(GuestResultError::Executor(fault)),
    );
    drop(executor);

    // This deliberately bypasses image verification to exercise host
    // precedence when a marker exists but execution fails before the sentinel.
    for (last_word, cutoff) in [(0x0000_006f_u32, true), (EBREAK, false)] {
        let mut bytes = program.machine_code().to_vec();
        bytes
            .last_chunk_mut::<4>()
            .unwrap()
            .copy_from_slice(&last_word.to_le_bytes());
        let entries = program.termination_entry_pcs();
        let outcome = execute_program(
            String::new(),
            bytes,
            PublisherStops {
                entries,
                terminal_routes: None,
                resource_pc: entries.last().copied(),
                partition: FrameMemoryPartition::new(0, Some(64)).unwrap(),
            },
            &[U256::MAX, U256::from(33)],
            12,
        );
        if cutoff {
            assert!(matches!(
                outcome,
                Err(OrchestratorError::Executor(
                    ExecutorError::InstructionLimitExceeded { .. },
                ))
            ));
        } else {
            assert!(matches!(
                outcome,
                Err(OrchestratorError::Executor(ExecutorError::ExecutionFault {
                    executed_instructions: 6,
                    ..
                },))
            ));
        }
    }
}

#[test]
fn mstore_mixed_growth_and_reuse_are_nonrepeating_and_fresh() {
    // Two arithmetic occurrences, a growing store, then a store into active
    // memory that crosses a page boundary.
    let code = [
        0x60, 7, 0x60, 4, 0x03, 0x60, 1, 0x01, 0x50, 0x52, 0x52, 0x00,
    ];
    let program = compile_evm_bytecode(&code).unwrap();
    let stack = [
        U256::from(42),
        U256::from(4095),
        U256::MAX,
        U256::from(4096),
    ];
    let gas = 1000;
    let mut executor = seeded(&program, &stack, gas);
    let (entry, body) = trace(
        &mut executor,
        &program,
        ENTRY_PC,
        program.termination_entry_pcs(),
        program.instruction_limit(),
    );
    assert_eq!(entry, program.termination_entry_pcs()[0]);
    let (sentinel, publisher) = trace(
        &mut executor,
        &program,
        entry,
        &[EXIT_PC],
        program.instruction_limit() - body.len() as u64,
    );
    assert_eq!(sentinel, EXIT_PC);
    assert_eq!(body.len(), 395);
    assert_eq!(publisher.len(), 9);
    assert!(publisher.iter().all(|pc| !body.contains(pc)));
    assert_eq!(metadata(&mut executor, 0x38), 129);
    let mut expected = [0; 36];
    expected[32] = 42;
    expected[33] = 255;
    assert_eq!(read(&mut executor, MEMORY_BASE + 4094, 36), expected);
    assert_eq!(read(&mut executor, MEMORY_BASE, 64), [0; 64]);
    let canonical = execute_guest_evm_bytecode_with_initial_stack(&code, &stack, gas).unwrap();
    assert_eq!(
        canonical.instruction_metrics().opcode_body(),
        body.len() as u64
    );
    assert_eq!(canonical.instruction_metrics().guest_termination(), 9);
    assert_eq!(
        canonical.guest_result().remaining_gas(),
        gas - 23 - integer_cost(129) as u64
    );
    drop(executor);
    let mut fresh = seeded(&program, &[], 0);
    assert_eq!(read(&mut fresh, MEMORY_BASE + 4094, 36), [0; 36]);
    assert_eq!(metadata(&mut fresh, 0x38), 0);
}

#[test]
fn mstore_canonical_last_byte_and_first_overrun() {
    let program = compile_evm_bytecode(MSTORE).unwrap();
    let window = UNASSIGNED_REGION;
    let budget = integer_cost(window.size() / 32 + 1) as u64 + 3;
    let stack = [U256::MAX, U256::from(window.size() - 32)];
    let mut executor = seeded(&program, &stack, budget);
    let body = executor
        .execute_until(
            ENTRY_PC,
            program.termination_entry_pcs(),
            program.instruction_limit(),
        )
        .unwrap();
    assert_eq!(body.exit_pc, program.termination_entry_pcs()[0]);
    assert_eq!(
        read(&mut executor, window.end() - 33, 34),
        [&[0], &[255; 32][..], &[0]].concat()
    );
    assert_eq!(metadata(&mut executor, 0x38), window.size() / 32);
    drop(executor);

    let stack = [U256::MAX, U256::from(window.size() - 31)];
    assert_eq!(
        execute_guest_evm_bytecode_with_initial_stack(MSTORE, &stack, budget),
        Err(OrchestratorError::MemoryCapacityExceeded {
            requested_words: window.size() / 32 + 1,
            available_words: window.size() / 32,
        }),
    );
}
