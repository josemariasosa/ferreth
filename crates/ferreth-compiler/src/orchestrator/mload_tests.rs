use super::mstore_tests::{check_stack, metadata, read, seeded_for_window, trace};
use super::*;
use crate::rv64::{
    memory::{EVM_STACK_REGION, MAX_AFFORDABLE_MEMORY_WORDS},
    verify::{Fragment, VerifiedImage},
};

const MLOAD: &[u8] = &[0x51];
const MEMORY_BASE: u64 = EVM_STACK_REGION.end();

fn memory_cost(words: u64) -> u128 {
    let words = u128::from(words);
    3 * words + words * words / 512
}

#[test]
fn mload_capacity_follows_affordability_and_preserves_prior_memory() {
    let code = [0x52, 0x51];
    let window = 64;
    let stack = [U256::from(33), U256::from(42), U256::ZERO];
    let program = compile_evm_bytecode(&code).unwrap();
    let entries = program.termination_entry_pcs();
    let limit = program.instruction_limit();
    let original = {
        let mut bytes = [0; 32];
        bytes[31] = 42;
        bytes
    };
    let mut expected_memory = [0; 64];
    expected_memory[..32].copy_from_slice(&original);

    for (gas, expected_entry, expected_remaining) in
        [(15, *entries.last().unwrap(), 6), (14, entries[2], 5)]
    {
        let mut executor = seeded_for_window(&program, &stack, gas, window);
        let (entry, body) = trace(&mut executor, &program, ENTRY_PC, entries, limit);
        assert_eq!(entry, expected_entry);
        check_stack(&mut executor, &[U256::from(33)]);
        assert_eq!(metadata(&mut executor, 0x20), expected_remaining);
        assert_eq!(metadata(&mut executor, 0x38), 1);
        assert_eq!(read(&mut executor, MEMORY_BASE, 64), expected_memory);
        assert!(body.len() < limit as usize);

        let (assembly, image) = program.clone().into_parts();
        let outcome = execute_verified_program(assembly, image, window, &stack, gas);
        if gas == 15 {
            assert_eq!(
                outcome,
                Err(OrchestratorError::MemoryCapacityExceeded {
                    requested_words: 3,
                    available_words: 2,
                })
            );
        } else {
            let result = outcome.unwrap().guest_result().clone();
            assert_eq!(result.exception_code(), 3);
            assert_eq!(result.remaining_gas(), 0);
            assert_eq!(result.stack(), &[U256::from(33)]);
        }
    }

    let exact = compile_evm_bytecode(MLOAD).unwrap();
    let offset = U256::from(32);
    let mut executor = seeded_for_window(&exact, &[offset], 9, window);
    let (entry, body) = trace(
        &mut executor,
        &exact,
        ENTRY_PC,
        exact.termination_entry_pcs(),
        exact.instruction_limit(),
    );
    assert_eq!(entry, exact.termination_entry_pcs()[0]);
    check_stack(&mut executor, &[U256::ZERO]);
    assert_eq!(metadata(&mut executor, 0x38), 2);
    assert_eq!(read(&mut executor, MEMORY_BASE, 64), [0; 64]);
    let (_, terminal) = trace(
        &mut executor,
        &exact,
        entry,
        &[EXIT_PC],
        exact.instruction_limit() - body.len() as u64,
    );
    assert!(body.iter().all(|pc| !terminal.contains(pc)));
    assert_eq!(
        execute_guest_evm_bytecode_with_initial_stack(MLOAD, &[offset], 9)
            .unwrap()
            .guest_result()
            .stack(),
        &[U256::ZERO]
    );
}

#[test]
fn mload_full_u64_gas_domain_has_exact_and_one_short_cost_boundaries() {
    let words = MAX_AFFORDABLE_MEMORY_WORDS;
    let offset = U256::from(words * 32 - 32);
    let exact_gas = u64::try_from(memory_cost(words) + 3).unwrap();
    let program = compile_evm_bytecode(MLOAD).unwrap();
    for (gas, resource) in [(exact_gas, true), (exact_gas - 1, false)] {
        let (assembly, image) = program.clone().into_parts();
        let result = execute_verified_program(assembly, image, 64, &[offset], gas);
        if resource {
            assert_eq!(
                result,
                Err(OrchestratorError::MemoryCapacityExceeded {
                    requested_words: words,
                    available_words: 2,
                })
            );
        } else {
            let result = result.unwrap().guest_result().clone();
            assert_eq!(result.exception_code(), 3);
            assert_eq!(result.remaining_gas(), 0);
            assert_eq!(result.stack(), &[offset]);
        }
    }

    let above_limit = U256::from(words * 32 - 31);
    let result = execute_guest_evm_bytecode_with_initial_stack(MLOAD, &[above_limit], u64::MAX)
        .unwrap()
        .guest_result()
        .clone();
    assert_eq!(result.exception_code(), 3);
    assert_eq!(result.stack(), &[above_limit]);
}

#[test]
fn mload_final_image_is_exact_and_reads_runtime_memory_capacity() {
    let program = compile_evm_bytecode(MLOAD).unwrap();
    let decoded = crate::decode_detailed(MLOAD).unwrap();
    let expected_fragment = Fragment::from_decoded(&decoded[0], MLOAD).unwrap();
    assert!(Fragment::from_decoded(&decoded[0], &[0x52]).is_err());
    assert!(Fragment::from_decoded(&decoded[0], &[]).is_err());
    let bytes = program.machine_code();
    let entries = program.termination_entry_pcs();
    let verify = |image: Vec<u8>, publisher_pcs: &[u64]| {
        VerifiedImage::new(
            image,
            [expected_fragment].into_iter(),
            publisher_pcs.to_vec(),
        )
    };
    verify(bytes.to_vec(), entries).unwrap();
    assert_eq!(entries[0], ENTRY_PC + 168 * 4);
    assert_eq!(entries.len(), 4);

    for (index, word) in bytes.as_chunks::<4>().0.iter().enumerate() {
        let original = u32::from_le_bytes(*word);
        for replacement in [original ^ (1 << 20), 0x0000_0013] {
            assert_ne!(replacement, original);
            let mut mutated = bytes.to_vec();
            mutated[index * 4..index * 4 + 4].copy_from_slice(&replacement.to_le_bytes());
            assert!(
                verify(mutated, entries).is_err(),
                "accepted MLOAD word {index}"
            );
        }
    }

    // Mutate runtime capacity load offset (0xa8 -> 0xa0) and verify rejection.
    let mut wrong_capacity_offset = bytes.to_vec();
    let capacity_word = 8 + 42;
    let original = u32::from_le_bytes(
        wrong_capacity_offset[capacity_word * 4..capacity_word * 4 + 4]
            .try_into()
            .unwrap(),
    );
    assert_eq!(original >> 20, 0xa8);
    let replacement = (original & 0x000f_ffff) | (0xa0 << 20);
    wrong_capacity_offset[capacity_word * 4..capacity_word * 4 + 4]
        .copy_from_slice(&replacement.to_le_bytes());
    assert!(
        verify(wrong_capacity_offset, entries).is_err(),
        "accepted MLOAD reading wrong metadata offset for capacity"
    );

    let mut wrong_limb_order = bytes.to_vec();
    let load_word = 8 + 51;
    let original = u32::from_le_bytes(
        wrong_limb_order[load_word * 4..load_word * 4 + 4]
            .try_into()
            .unwrap(),
    );
    assert_eq!(original >> 20, 24);
    let replacement = (original & 0x000f_ffff) | (16 << 20);
    wrong_limb_order[load_word * 4..load_word * 4 + 4].copy_from_slice(&replacement.to_le_bytes());
    assert!(
        verify(wrong_limb_order, entries).is_err(),
        "accepted a byte load from the wrong MLOAD limb"
    );

    let mut wrong_shift = bytes.to_vec();
    let shift_word = 8 + 52;
    let original = u32::from_le_bytes(
        wrong_shift[shift_word * 4..shift_word * 4 + 4]
            .try_into()
            .unwrap(),
    );
    assert_eq!((original >> 20) & 0x3f, 56);
    let replacement = (original & !0x03f0_0000) | (55 << 20);
    wrong_shift[shift_word * 4..shift_word * 4 + 4].copy_from_slice(&replacement.to_le_bytes());
    assert!(
        verify(wrong_shift, entries).is_err(),
        "accepted an incorrect MLOAD byte shift"
    );

    let mut extra = bytes.to_vec();
    extra.extend_from_slice(&0x00fe_0023_u32.to_le_bytes());
    assert!(verify(extra, entries).is_err());
    let mut wrong_role = entries.to_vec();
    wrong_role.swap(1, 2);
    assert!(verify(bytes.to_vec(), &wrong_role).is_err());
}
