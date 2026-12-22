use super::mstore_tests::{check_stack, metadata, read, trace};
use super::*;
use crate::rv64::{
    guest::{
        encode_frame_inputs_record, initialize_guest_frame_state, GuestExecutionStatus,
        GUEST_METADATA_CALLER_OFFSET,
    },
    memory::{FrameMemoryPartition, METADATA_REGION},
    verify::{Fragment, VerifiedImage},
};
use alloy_primitives::Address;

const CALLER_ADDR: [u8; 20] = [
    0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1d, 0x1e, 0x1f,
    0x20, 0x21, 0x22, 0x23,
];
const ASCENDING_VALUE: [u8; 32] = [
    0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f, 0x10,
    0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1d, 0x1e, 0x1f, 0x20,
];

fn caller_word(address: Address) -> U256 {
    let mut bytes = [0u8; 32];
    bytes[12..].copy_from_slice(address.as_slice());
    U256::from_be_bytes(bytes)
}

fn seeded_with_inputs(
    program: &CompiledRv64Program,
    stack: &[U256],
    inputs: &FrameInputs,
    gas: u64,
) -> RvemuExecutor {
    let mut executor = RvemuExecutor::new().unwrap();
    executor.load_code(program.machine_code()).unwrap();
    executor
        .write_memory(EXIT_PC, &EBREAK.to_le_bytes())
        .unwrap();
    initialize_guest_frame_state(&mut executor, gas, inputs).unwrap();
    for (slot, &word) in stack.iter().enumerate() {
        write_evm_word(&mut executor, slot, word).unwrap();
    }
    executor.write_register(
        IntegerRegister::EVM_STACK_NEXT_FREE,
        EVM_STACK_REGION.start() + 32 * stack.len() as u64,
    );
    executor
}

#[test]
fn caller_and_callvalue_final_images_are_exact_and_reject_semantic_mutations() {
    for (opcode, expected_offset, wrong_offset, mismatch_byte) in [
        (0x33u8, 0x58i32, 0x78i32, 0x34u8),
        (0x34u8, 0x78i32, 0x58i32, 0x33u8),
    ] {
        let code = [opcode];
        let program = compile_evm_bytecode(&code).unwrap();
        let decoded = crate::decode_detailed(&code).unwrap();
        let expected_fragment = Fragment::from_decoded(&decoded[0], &code).unwrap();
        assert!(Fragment::from_decoded(&decoded[0], &[mismatch_byte]).is_err());
        assert!(Fragment::from_decoded(&decoded[0], &[]).is_err());

        let bytes = program.machine_code();
        let entries = program.termination_entry_pcs();
        // 22 fragment words (8 static charge + 14 post-charge body) and
        // exactly [Normal, Overflow, OutOfGas] publishers (no Underflow/Resource).
        assert_eq!(entries.len(), 3);
        assert_eq!(entries[0], ENTRY_PC + 22 * 4);
        assert_eq!(program.normal_termination_instructions(), 9);
        assert_eq!(program.exceptional_termination_instructions(), 20);

        let verify = |image: Vec<u8>, publisher_pcs: &[u64]| {
            VerifiedImage::new(
                image,
                [expected_fragment].into_iter(),
                publisher_pcs.to_vec(),
            )
        };
        verify(bytes.to_vec(), entries).unwrap();

        // Single-word corruption sweep across the entire linked image.
        for (index, word) in bytes.as_chunks::<4>().0.iter().enumerate() {
            let original = u32::from_le_bytes(*word);
            for replacement in [original ^ (1 << 20), 0x0000_0013] {
                assert_ne!(replacement, original);
                let mut mutated = bytes.to_vec();
                mutated[index * 4..index * 4 + 4].copy_from_slice(&replacement.to_le_bytes());
                assert!(
                    verify(mutated, entries).is_err(),
                    "accepted mutated word {index} for opcode 0x{opcode:02x}"
                );
            }
        }

        // Targeted mutation 1: swap CALLER (+0x58) and CALLVALUE (+0x78) field offset.
        let first_load = 8 + 3;
        let mut swapped_field = bytes.to_vec();
        let orig_ld = u32::from_le_bytes(
            swapped_field[first_load * 4..first_load * 4 + 4]
                .try_into()
                .unwrap(),
        );
        assert_eq!((orig_ld >> 20) as i32, expected_offset);
        let bad_ld = (orig_ld & 0x000f_ffff) | ((wrong_offset as u32 & 0xfff) << 20);
        swapped_field[first_load * 4..first_load * 4 + 4].copy_from_slice(&bad_ld.to_le_bytes());
        assert!(verify(swapped_field, entries).is_err());

        // Targeted mutation 2: swap destination limb order (store limb 0 into +8(s1)).
        let first_store = 8 + 4;
        let mut wrong_limb = bytes.to_vec();
        let bad_sd: u32 = 0x0054_b423; // sd t0, 8(s1) instead of sd t0, 0(s1)
        wrong_limb[first_store * 4..first_store * 4 + 4].copy_from_slice(&bad_sd.to_le_bytes());
        assert!(verify(wrong_limb, entries).is_err());

        // Targeted mutation 3: replace metadata ld with a metadata sd (immutability violation).
        let mut mutates_metadata = bytes.to_vec();
        let imm = expected_offset as u32 & 0xfff;
        let bad_meta_sd =
            ((imm >> 5) << 25) | (5 << 20) | (6 << 15) | (3 << 12) | ((imm & 31) << 7) | 0x23;
        mutates_metadata[first_load * 4..first_load * 4 + 4]
            .copy_from_slice(&bad_meta_sd.to_le_bytes());
        assert!(verify(mutates_metadata, entries).is_err());

        // Targeted mutation 4: bypass stack overflow guard (bgeu -> nop).
        let guard_word = 8 + 2;
        let mut bypassed_guard = bytes.to_vec();
        bypassed_guard[guard_word * 4..guard_word * 4 + 4]
            .copy_from_slice(&0x0000_0013_u32.to_le_bytes());
        assert!(verify(bypassed_guard, entries).is_err());

        // Targeted mutation 5: extra trailing word or reordered publishers.
        let mut extra = bytes.to_vec();
        extra.extend_from_slice(&0x0000_0013_u32.to_le_bytes());
        assert!(verify(extra, entries).is_err());
        let mut reordered = entries.to_vec();
        reordered.swap(1, 2);
        assert!(verify(bytes.to_vec(), &reordered).is_err());
    }
}

#[test]
fn caller_and_callvalue_preserve_immutability_registers_and_nonrepeating_pcs() {
    let inputs = FrameInputs::new(
        Address::from(CALLER_ADDR),
        U256::from_be_bytes(ASCENDING_VALUE),
    );
    let expected_frame_block =
        encode_frame_inputs_record(&inputs, FrameMemoryPartition::new(0, None).unwrap());
    let program = compile_evm_bytecode(&[0x33, 0x34, 0x00]).unwrap();
    let entries = program.termination_entry_pcs();

    let mut executor = seeded_with_inputs(&program, &[], &inputs, 10);
    let sp = IntegerRegister::STACK_POINTER;
    let ra = IntegerRegister::RETURN_ADDRESS;
    executor.write_register(sp, 0xbfff_ffc0);
    executor.write_register(ra, 0x8000_1234);

    let (entry, body) = trace(
        &mut executor,
        &program,
        ENTRY_PC,
        entries,
        program.instruction_limit(),
    );
    assert_eq!(entry, entries[0]);
    assert_eq!(body.len(), 41); // 20 + 20 + 1 (STOP)
    let (sentinel, terminal) = trace(
        &mut executor,
        &program,
        entry,
        &[EXIT_PC],
        program.instruction_limit() - body.len() as u64,
    );
    assert_eq!(sentinel, EXIT_PC);
    assert_eq!(terminal.len(), 9);
    assert!(terminal.iter().all(|pc| !body.contains(pc)));

    check_stack(
        &mut executor,
        &[caller_word(inputs.caller()), inputs.call_value()],
    );
    assert_eq!(metadata(&mut executor, 0x20), 6);
    assert_eq!(metadata(&mut executor, 0x38), 0); // Zero EVM memory expansion.
    assert_eq!(
        read(
            &mut executor,
            METADATA_REGION.start() + GUEST_METADATA_CALLER_OFFSET as u64,
            expected_frame_block.len(),
        ),
        expected_frame_block
    );
    assert_eq!(executor.read_register(sp), 0xbfff_ffc0);
    assert_eq!(executor.read_register(ra), 0x8000_1234);
    assert_eq!(
        executor.read_register(IntegerRegister::EVM_STACK_BASE),
        EVM_STACK_REGION.start()
    );
}

#[test]
fn caller_and_callvalue_enforce_charge_first_oog_and_overflow_preservation() {
    let inputs = FrameInputs::new(
        Address::from(CALLER_ADDR),
        U256::from_be_bytes(ASCENDING_VALUE),
    );
    let full_stack: Vec<_> = (0..EVM_STACK_CAPACITY).map(|i| U256::from(i + 1)).collect();

    for opcode in [0x33u8, 0x34] {
        let program = compile_evm_bytecode(&[opcode, 0x00]).unwrap();
        let entries = program.termination_entry_pcs();

        // Depth 1024 with gas 1 -> OOG (code 3) before overflow check.
        let oog =
            execute_compiled_program_with_frame_inputs(&program, &full_stack, &inputs, 1).unwrap();
        assert_eq!(
            oog.guest_result().status(),
            GuestExecutionStatus::GuestException
        );
        assert_eq!(
            oog.guest_result().exception_code(),
            crate::compiler::OUT_OF_GAS_EXCEPTION_CODE
        );
        assert_eq!(oog.guest_result().remaining_gas(), 0);
        assert_eq!(oog.guest_result().stack(), full_stack.as_slice());
        assert_eq!(oog.instruction_metrics().opcode_body(), 6);
        assert_eq!(oog.instruction_metrics().guest_termination(), 10);

        // Depth 1024 with gas 2 and gas 10 -> StackOverflow (code 1), settled 0.
        for gas in [2u64, 10] {
            let mut executor = seeded_with_inputs(&program, &full_stack, &inputs, gas);
            let (entry, body) = trace(
                &mut executor,
                &program,
                ENTRY_PC,
                entries,
                program.instruction_limit(),
            );
            assert_eq!(entry, entries[1]);
            assert_eq!(body.len(), 11);
            // Live gas before publisher reflects the paid static 2-gas debit.
            assert_eq!(metadata(&mut executor, 0x20), gas - 2);
            check_stack(&mut executor, &full_stack);

            let ovf =
                execute_compiled_program_with_frame_inputs(&program, &full_stack, &inputs, gas)
                    .unwrap();
            assert_eq!(
                ovf.guest_result().status(),
                GuestExecutionStatus::GuestException
            );
            assert_eq!(
                ovf.guest_result().exception_code(),
                crate::compiler::PROVISIONAL_STACK_OVERFLOW_EXCEPTION_CODE
            );
            assert_eq!(ovf.guest_result().remaining_gas(), 0);
            assert_eq!(ovf.guest_result().gas_used(), gas);
            assert_eq!(ovf.guest_result().stack(), full_stack.as_slice());
        }
    }
}

#[test]
fn single_verified_image_reuses_cleanly_across_distinct_frame_inputs() {
    // CALLER; CALLVALUE; ADD; GAS; STOP
    let program = compile_evm_bytecode(&[0x33, 0x34, 0x01, 0x5a, 0x00]).unwrap();
    let cases = [
        (FrameInputs::default(), 10u64),
        (
            FrameInputs::new(
                Address::from(CALLER_ADDR),
                U256::from_be_bytes(ASCENDING_VALUE),
            ),
            u64::MAX,
        ),
        (
            FrameInputs::new(Address::repeat_byte(0xff), U256::MAX),
            9u64,
        ),
    ];

    for (inputs, gas) in cases {
        let result =
            execute_compiled_program_with_frame_inputs(&program, &[], &inputs, gas).unwrap();
        assert_eq!(result.machine_code(), program.machine_code());
        let expected_sum = caller_word(inputs.caller()).wrapping_add(inputs.call_value());
        let expected_rem = gas - 9; // 2 + 2 + 3 + 2
        assert_eq!(result.guest_result().status(), GuestExecutionStatus::Normal);
        assert_eq!(result.guest_result().remaining_gas(), expected_rem);
        assert_eq!(
            result.guest_result().stack(),
            &[expected_sum, U256::from(expected_rem)]
        );
    }

    // Legacy entry point uses default zero FrameInputs.
    let legacy = execute_guest_evm_bytecode(&[0x33, 0x34, 0x00], 4).unwrap();
    assert_eq!(legacy.guest_result().stack(), &[U256::ZERO, U256::ZERO]);
    assert_eq!(legacy.guest_result().remaining_gas(), 0);
}

#[test]
fn calldatasize_final_image_is_exact_and_rejects_semantic_mutations() {
    let code = [0x36u8];
    let program = compile_evm_bytecode(&code).unwrap();
    let decoded = crate::decode_detailed(&code).unwrap();
    let expected_fragment = Fragment::from_decoded(&decoded[0], &code).unwrap();
    assert!(Fragment::from_decoded(&decoded[0], &[0x35]).is_err());
    assert!(Fragment::from_decoded(&decoded[0], &[]).is_err());

    let bytes = program.machine_code();
    let entries = program.termination_entry_pcs();
    // 19 fragment words (8 static charge + 11 post-charge body) and
    // [Normal, Overflow, OutOfGas] publishers (no Underflow/Resource).
    assert_eq!(entries.len(), 3);
    assert_eq!(entries[0], ENTRY_PC + 19 * 4);
    assert_eq!(program.normal_termination_instructions(), 9);
    assert_eq!(program.exceptional_termination_instructions(), 20);

    let verify = |image: Vec<u8>, publisher_pcs: &[u64]| {
        VerifiedImage::new(
            image,
            [expected_fragment].into_iter(),
            publisher_pcs.to_vec(),
        )
    };
    verify(bytes.to_vec(), entries).unwrap();

    // Whole-image single-word mutation sweep.
    for (index, word) in bytes.as_chunks::<4>().0.iter().enumerate() {
        let original = u32::from_le_bytes(*word);
        for replacement in [original ^ (1 << 20), 0x0000_0013] {
            assert_ne!(replacement, original);
            let mut mutated = bytes.to_vec();
            mutated[index * 4..index * 4 + 4].copy_from_slice(&replacement.to_le_bytes());
            assert!(
                verify(mutated, entries).is_err(),
                "CALLDATASIZE verifier accepted mutated word {index}"
            );
        }
    }

    // Targeted 1: wrong metadata offset (+0xa0 calldata_base or +0xa8 capacity or +0x20 gas).
    let ld_word = 8 + 3;
    let orig_ld = u32::from_le_bytes(bytes[ld_word * 4..ld_word * 4 + 4].try_into().unwrap());
    assert_eq!(orig_ld, 0x0983_3283); // ld t0, 152(t1)
    for wrong_offset in [0x20u32, 0xa0, 0xa8] {
        let mut mutated = bytes.to_vec();
        let bad_ld = (orig_ld & 0x000f_ffff) | ((wrong_offset & 0xfff) << 20);
        mutated[ld_word * 4..ld_word * 4 + 4].copy_from_slice(&bad_ld.to_le_bytes());
        assert!(verify(mutated, entries).is_err());
    }

    // Targeted 2: replace metadata ld with metadata sd (immutability violation).
    let mut meta_store = bytes.to_vec();
    let imm = 0x98u32;
    let bad_sd = ((imm >> 5) << 25) | (5 << 20) | (6 << 15) | (3 << 12) | ((imm & 31) << 7) | 0x23;
    meta_store[ld_word * 4..ld_word * 4 + 4].copy_from_slice(&bad_sd.to_le_bytes());
    assert!(verify(meta_store, entries).is_err());

    // Targeted 3: drop upper-limb zero store (`sd zero, 8(s1)` -> nop).
    let mut missing_zero = bytes.to_vec();
    missing_zero[(8 + 5) * 4..(8 + 5) * 4 + 4].copy_from_slice(&0x0000_0013_u32.to_le_bytes());
    assert!(verify(missing_zero, entries).is_err());

    // Targeted 4: bypass stack overflow guard (`bgeu` -> nop).
    let mut bypassed_guard = bytes.to_vec();
    bypassed_guard[(8 + 2) * 4..(8 + 2) * 4 + 4].copy_from_slice(&0x0000_0013_u32.to_le_bytes());
    assert!(verify(bypassed_guard, entries).is_err());

    // Targeted 5: extra trailing word or reordered publishers.
    let mut extra = bytes.to_vec();
    extra.extend_from_slice(&0x0000_0013_u32.to_le_bytes());
    assert!(verify(extra, entries).is_err());
    let mut reordered = entries.to_vec();
    reordered.swap(1, 2);
    assert!(verify(bytes.to_vec(), &reordered).is_err());
}

#[test]
fn calldataload_final_image_is_exact_and_rejects_semantic_mutations() {
    let code = [0x35u8];
    let program = compile_evm_bytecode(&code).unwrap();
    let decoded = crate::decode_detailed(&code).unwrap();
    let expected_fragment = Fragment::from_decoded(&decoded[0], &code).unwrap();
    assert!(Fragment::from_decoded(&decoded[0], &[0x36]).is_err());
    assert!(Fragment::from_decoded(&decoded[0], &[]).is_err());

    let bytes = program.machine_code();
    let entries = program.termination_entry_pcs();
    // 197 fragment words (8 static charge + 189 post-charge body) and
    // [Normal, Underflow, OutOfGas] publishers (no Overflow/Resource).
    assert_eq!(entries.len(), 3);
    assert_eq!(entries[0], ENTRY_PC + 197 * 4);
    assert_eq!(program.normal_termination_instructions(), 9);
    assert_eq!(program.exceptional_termination_instructions(), 20);

    let verify = |image: Vec<u8>, publisher_pcs: &[u64]| {
        VerifiedImage::new(
            image,
            [expected_fragment].into_iter(),
            publisher_pcs.to_vec(),
        )
    };
    verify(bytes.to_vec(), entries).unwrap();

    // Whole-image single-word mutation sweep.
    for (index, word) in bytes.as_chunks::<4>().0.iter().enumerate() {
        let original = u32::from_le_bytes(*word);
        for replacement in [original ^ (1 << 20), 0x0000_0013] {
            assert_ne!(replacement, original);
            let mut mutated = bytes.to_vec();
            mutated[index * 4..index * 4 + 4].copy_from_slice(&replacement.to_le_bytes());
            assert!(
                verify(mutated, entries).is_err(),
                "CALLDATALOAD verifier accepted mutated word {index}"
            );
        }
    }

    let replace_word = |word_index: usize, replacement: u32| {
        let mut mutated = bytes.to_vec();
        mutated[word_index * 4..word_index * 4 + 4].copy_from_slice(&replacement.to_le_bytes());
        mutated
    };
    let word_at = |word_index: usize| {
        u32::from_le_bytes(
            bytes[word_index * 4..word_index * 4 + 4]
                .try_into()
                .unwrap(),
        )
    };

    // Targeted 1: bypass stack underflow guard (`bltu s1, t2` -> nop).
    assert!(verify(replace_word(8 + 1, 0x0000_0013), entries).is_err());

    // Targeted 2: bypass full-width upper-limb check (`bne a4, zero` -> nop).
    assert!(verify(replace_word(8 + 7, 0x0000_0013), entries).is_err());

    // Targeted 3: flip `bgeu a0, a1` polarity (`bgeu` -> `bltu`) or bypass (`nop`).
    assert!(verify(replace_word(8 + 10, word_at(8 + 10) ^ (1 << 12)), entries).is_err());
    assert!(verify(replace_word(8 + 10, 0x0000_0013), entries).is_err());

    // Targeted 4: swap metadata offsets `+0x98` (calldata_len) and `+0xa0` (calldata_base).
    assert_eq!(word_at(8 + 9) >> 20, 0x98);
    assert_eq!(word_at(8 + 12) >> 20, 0xa0);
    let swapped_len = (word_at(8 + 9) & 0x000f_ffff) | (0xa0 << 20);
    let swapped_base = (word_at(8 + 12) & 0x000f_ffff) | (0x98 << 20);
    assert!(verify(replace_word(8 + 9, swapped_len), entries).is_err());
    assert!(verify(replace_word(8 + 12, swapped_base), entries).is_err());

    // Targeted 5: replace metadata `ld` on `+0x98` / `+0xa0` with `sd` (immutability violation).
    let encode_meta_sd = |rs2: u32, imm: u32| {
        ((imm >> 5) << 25) | (rs2 << 20) | (6 << 15) | (3 << 12) | ((imm & 31) << 7) | 0x23
    };
    assert!(verify(replace_word(8 + 9, encode_meta_sd(11, 0x98)), entries).is_err());
    assert!(verify(replace_word(8 + 12, encode_meta_sd(28, 0xa0)), entries).is_err());

    // Targeted 6: remove per-byte `bgeu t2, a2, store` guard in limb 0 and limb 3.
    let limb0_byte0_guard = 8 + 14 + 2;
    let limb3_byte7_guard = 8 + 14 + 3 * 42 + 1 + 7 * 5 + 1;
    assert!(verify(replace_word(limb0_byte0_guard, 0x0000_0013), entries).is_err());
    assert!(verify(replace_word(limb3_byte7_guard, 0x0000_0013), entries).is_err());

    // Targeted 7: replace `lbu a4, 0(t3)` (limb 3, byte 0) with `sb a4, 0(t3)` (calldata write).
    let limb3_byte0_lbu = 8 + 14 + 3 * 42 + 3;
    assert_eq!(word_at(limb3_byte0_lbu) & 0x7f, 0x03);
    let bad_sb = (14u32 << 20) | (28 << 15) | 0x23;
    assert!(verify(replace_word(limb3_byte0_lbu, bad_sb), entries).is_err());

    // Targeted 8: corrupt big-endian shift (`slli a4, a4, 56` -> `slli a4, a4, 48`).
    let limb3_byte0_slli = limb3_byte0_lbu + 1;
    assert_eq!(word_at(limb3_byte0_slli) >> 20, 56);
    let bad_slli = (word_at(limb3_byte0_slli) & 0x000f_ffff) | (48 << 20);
    assert!(verify(replace_word(limb3_byte0_slli, bad_slli), entries).is_err());

    // Targeted 9: drop zero-word limb store (`sd zero, -8(s1)` -> nop).
    assert!(verify(replace_word(8 + 186, 0x0000_0013), entries).is_err());

    // Targeted 10: introduce a backward jump (cycle) at continuation `jal`.
    let self_loop_jal: u32 = 0x0000_006f; // jal zero, 0
    assert!(verify(replace_word(8 + 182, self_loop_jal), entries).is_err());
}

#[test]
fn calldatasize_and_calldataload_preserve_immutability_dirty_padding_and_nonrepeating_pcs() {
    // CALLDATASIZE; PUSH0; CALLDATALOAD; PUSH1 1; CALLDATALOAD; PUSH1 32; CALLDATALOAD; STOP
    let code = [0x36, 0x5f, 0x35, 0x60, 0x01, 0x35, 0x60, 0x20, 0x35, 0x00];
    let program = compile_evm_bytecode(&code).unwrap();
    let entries = program.termination_entry_pcs();

    // 33-byte calldata reserves 64 bytes at [0xbfff_0000 - 64, 0xbfff_0000), leaving
    // 31 trailing padding bytes in [calldata_base + 33, 0xbfff_0000).
    let calldata: Vec<u8> = (1u8..=33).collect();
    let inputs = FrameInputs::new(
        Address::from(CALLER_ADDR),
        U256::from_be_bytes(ASCENDING_VALUE),
    )
    .with_calldata(calldata.clone());
    let partition = FrameMemoryPartition::new(calldata.len() as u64, None).unwrap();
    let expected_frame_block = encode_frame_inputs_record(&inputs, partition);

    let mut executor = seeded_with_inputs(&program, &[], &inputs, 100);
    // Deliberately dirty the 31 trailing padding bytes after calldata AND the
    // first byte of NATIVE_STACK_REGION (`0xbfff_0000`) to prove CALLDATALOAD
    // never reads past `calldata_base + calldata_len`.
    executor
        .write_memory(
            partition.calldata_base() + calldata.len() as u64,
            &[0xff; 31],
        )
        .unwrap();
    executor
        .write_memory(UNASSIGNED_REGION.end(), &[0xee; 8])
        .unwrap();

    let sp = IntegerRegister::STACK_POINTER;
    let ra = IntegerRegister::RETURN_ADDRESS;
    executor.write_register(sp, 0xbfff_ffc0);
    executor.write_register(ra, 0x8000_4321);

    let (entry, body) = trace(
        &mut executor,
        &program,
        ENTRY_PC,
        entries,
        program.instruction_limit(),
    );
    assert_eq!(entry, entries[0]);
    let (sentinel, terminal) = trace(
        &mut executor,
        &program,
        entry,
        &[EXIT_PC],
        program.instruction_limit() - body.len() as u64,
    );
    assert_eq!(sentinel, EXIT_PC);
    assert_eq!(terminal.len(), 9);
    assert!(terminal.iter().all(|pc| !body.contains(pc)));

    let mut expected_at_0 = [0u8; 32];
    expected_at_0.copy_from_slice(&calldata[0..32]);
    let mut expected_at_1 = [0u8; 32];
    expected_at_1.copy_from_slice(&calldata[1..33]);
    let mut expected_at_32 = [0u8; 32];
    expected_at_32[0] = 33; // Bytes 1..32 MUST be 0x00 despite 0xff padding in DRAM!

    check_stack(
        &mut executor,
        &[
            U256::from(33),
            U256::from_be_bytes(expected_at_0),
            U256::from_be_bytes(expected_at_1),
            U256::from_be_bytes(expected_at_32),
        ],
    );
    // Gas: CALLDATASIZE(2)+PUSH0(2)+CALLDATALOAD(3)+PUSH1(3)+CALLDATALOAD(3)+PUSH1(3)+CALLDATALOAD(3) = 19.
    assert_eq!(metadata(&mut executor, 0x20), 81);
    assert_eq!(metadata(&mut executor, 0x38), 0); // Zero EVM memory expansion.
    assert_eq!(
        read(
            &mut executor,
            METADATA_REGION.start() + GUEST_METADATA_CALLER_OFFSET as u64,
            expected_frame_block.len(),
        ),
        expected_frame_block
    );
    assert_eq!(
        read(&mut executor, partition.calldata_base(), calldata.len()),
        calldata
    );
    assert_eq!(executor.read_register(sp), 0xbfff_ffc0);
    assert_eq!(executor.read_register(ra), 0x8000_4321);

    // Empty calldata never dereferences `calldata_base` (`0xbfff_0000`) even when dirty.
    let single_load = compile_evm_bytecode(&[0x35, 0x00]).unwrap();
    for offset in [U256::ZERO, U256::ONE, U256::from(u64::MAX), U256::MAX] {
        let mut exec = seeded_with_inputs(&single_load, &[offset], &FrameInputs::default(), 10);
        exec.write_memory(UNASSIGNED_REGION.end(), &[0xff; 32])
            .unwrap();
        let (exit_entry, _) = trace(
            &mut exec,
            &single_load,
            ENTRY_PC,
            single_load.termination_entry_pcs(),
            single_load.instruction_limit(),
        );
        assert_eq!(exit_entry, single_load.termination_entry_pcs()[0]);
        check_stack(&mut exec, &[U256::ZERO]);
        assert_eq!(metadata(&mut exec, 0x38), 0);
    }
}

#[test]
fn calldatasize_and_calldataload_enforce_charge_first_and_stack_bounds() {
    let inputs = FrameInputs::default().with_calldata((1u8..=40).collect::<Vec<_>>());
    let full_stack: Vec<_> = (0..EVM_STACK_CAPACITY).map(|i| U256::from(i + 1)).collect();

    // 1. CALLDATASIZE at depth 1024: gas 1 -> OOG, gas 2/10 -> StackOverflow.
    let size_prog = compile_evm_bytecode(&[0x36, 0x00]).unwrap();
    let oog =
        execute_compiled_program_with_frame_inputs(&size_prog, &full_stack, &inputs, 1).unwrap();
    assert_eq!(
        oog.guest_result().exception_code(),
        crate::compiler::OUT_OF_GAS_EXCEPTION_CODE
    );
    assert_eq!(oog.guest_result().remaining_gas(), 0);
    assert_eq!(oog.guest_result().stack(), full_stack.as_slice());

    for gas in [2u64, 10] {
        let mut executor = seeded_with_inputs(&size_prog, &full_stack, &inputs, gas);
        let (entry, _) = trace(
            &mut executor,
            &size_prog,
            ENTRY_PC,
            size_prog.termination_entry_pcs(),
            size_prog.instruction_limit(),
        );
        assert_eq!(entry, size_prog.termination_entry_pcs()[1]);
        assert_eq!(metadata(&mut executor, 0x20), gas - 2);
        check_stack(&mut executor, &full_stack);

        let ovf = execute_compiled_program_with_frame_inputs(&size_prog, &full_stack, &inputs, gas)
            .unwrap();
        assert_eq!(
            ovf.guest_result().exception_code(),
            crate::compiler::PROVISIONAL_STACK_OVERFLOW_EXCEPTION_CODE
        );
        assert_eq!(ovf.guest_result().remaining_gas(), 0);
        assert_eq!(ovf.guest_result().stack(), full_stack.as_slice());
    }

    // 2. CALLDATALOAD on empty stack: gas 0/2 -> OOG, gas 3/10 -> StackUnderflow.
    let load_prog = compile_evm_bytecode(&[0x35, 0x00]).unwrap();
    for gas in [0u64, 2] {
        let oog =
            execute_compiled_program_with_frame_inputs(&load_prog, &[], &inputs, gas).unwrap();
        assert_eq!(
            oog.guest_result().exception_code(),
            crate::compiler::OUT_OF_GAS_EXCEPTION_CODE
        );
        assert_eq!(oog.guest_result().remaining_gas(), 0);
        assert!(oog.guest_result().stack().is_empty());
    }
    for gas in [3u64, 10] {
        let mut executor = seeded_with_inputs(&load_prog, &[], &inputs, gas);
        let (entry, _) = trace(
            &mut executor,
            &load_prog,
            ENTRY_PC,
            load_prog.termination_entry_pcs(),
            load_prog.instruction_limit(),
        );
        assert_eq!(entry, load_prog.termination_entry_pcs()[1]);
        assert_eq!(metadata(&mut executor, 0x20), gas - 3);
        check_stack(&mut executor, &[]);

        let und =
            execute_compiled_program_with_frame_inputs(&load_prog, &[], &inputs, gas).unwrap();
        assert_eq!(
            und.guest_result().exception_code(),
            crate::compiler::PROVISIONAL_STACK_UNDERFLOW_EXCEPTION_CODE
        );
        assert_eq!(und.guest_result().remaining_gas(), 0);
        assert!(und.guest_result().stack().is_empty());
    }

    // 3. CALLDATALOAD at depth 1024 replaces top word in-place without overflow.
    let mut stack_1024 = full_stack.clone();
    stack_1024[1023] = U256::from(8);
    let oog_1024 =
        execute_compiled_program_with_frame_inputs(&load_prog, &stack_1024, &inputs, 2).unwrap();
    assert_eq!(
        oog_1024.guest_result().exception_code(),
        crate::compiler::OUT_OF_GAS_EXCEPTION_CODE
    );
    assert_eq!(oog_1024.guest_result().stack(), stack_1024.as_slice());

    let ok_1024 =
        execute_compiled_program_with_frame_inputs(&load_prog, &stack_1024, &inputs, 3).unwrap();
    assert_eq!(
        ok_1024.guest_result().status(),
        GuestExecutionStatus::Normal
    );
    assert_eq!(ok_1024.guest_result().remaining_gas(), 0);
    assert_eq!(ok_1024.guest_result().stack().len(), 1024);
    let expected_top = U256::from_be_bytes::<32>(std::array::from_fn(|i| (9 + i) as u8));
    assert_eq!(ok_1024.guest_result().stack()[1023], expected_top);
    assert_eq!(ok_1024.guest_result().stack()[..1023], stack_1024[..1023]);
}

#[test]
fn calldata_partition_derives_runtime_memory_capacity_and_isolates_calldata_bytes() {
    // 1. Direct partition error mapping exposes typed CalldataCapacityExceeded without
    //    allocating >1 GiB in host RAM.
    let aperture = UNASSIGNED_REGION.size();
    assert_eq!(
        map_partition_error(LayoutError::CalldataCapacityExceeded {
            calldata_bytes: aperture + 1,
            available_bytes: aperture,
        }),
        OrchestratorError::CalldataCapacityExceeded {
            calldata_bytes: aperture + 1,
            available_bytes: aperture,
        }
    );

    // 2. Explicit memory window overlapping high-end calldata reservation is rejected.
    let prog =
        compile_evm_bytecode(&[0x36, 0x5f, 0x35, 0x5f, 0x52, 0x60, 0x20, 0x5f, 0xf3]).unwrap();
    let one_byte = FrameInputs::default().with_calldata(vec![0xaa]);
    assert_eq!(
        execute_compiled_program_with_memory_window(&prog, &[], &one_byte, aperture, 100),
        Err(OrchestratorError::Layout(
            LayoutError::EvmMemoryWindowOverlapsCalldata {
                window_bytes: aperture,
                available_memory_bytes: aperture - 32,
                calldata_bytes: 1,
            }
        ))
    );
    assert_eq!(
        execute_compiled_program_with_memory_window(&prog, &[], &one_byte, aperture - 31, 100),
        Err(OrchestratorError::Layout(
            LayoutError::EvmMemoryWindowOverlapsCalldata {
                window_bytes: aperture - 31,
                available_memory_bytes: aperture - 32,
                calldata_bytes: 1,
            }
        ))
    );
    // Exact disjoint window (`aperture - 32`) succeeds.
    let fit =
        execute_compiled_program_with_memory_window(&prog, &[], &one_byte, aperture - 32, 100)
            .unwrap();
    let mut expected_aa = [0u8; 32];
    expected_aa[0] = 0xaa;
    assert_eq!(fit.guest_result().return_data(), expected_aa.as_slice());

    // 3. Zero-memory-word window (as when calldata fills the entire aperture):
    //    pure calldata + empty RETURN succeeds; any affordable memory write hits
    //    MemoryCapacityExceeded { requested_words: 1, available_words: 0 }.
    let pure_calldata = compile_evm_bytecode(&[0x36, 0x5f, 0x35, 0x5f, 0x5f, 0xf3]).unwrap();
    let zero_mem_ok =
        execute_compiled_program_with_memory_window(&pure_calldata, &[], &one_byte, 0, 100)
            .unwrap();
    assert_eq!(
        zero_mem_ok.guest_result().status(),
        GuestExecutionStatus::Normal
    );
    assert!(zero_mem_ok.guest_result().return_data().is_empty());
    assert_eq!(
        zero_mem_ok.guest_result().stack(),
        &[U256::ONE, U256::from_be_bytes(expected_aa)]
    );

    // MSTORE at offset 0 with 0 available memory words:
    // CALLDATASIZE(2)+PUSH0(2)+CALLDATALOAD(3)+PUSH0(2)+MSTORE(3+3) = 15 gas.
    let oog_at_zero =
        execute_compiled_program_with_memory_window(&prog, &[], &one_byte, 0, 14).unwrap();
    assert_eq!(
        oog_at_zero.guest_result().exception_code(),
        crate::compiler::OUT_OF_GAS_EXCEPTION_CODE
    );
    assert_eq!(
        execute_compiled_program_with_memory_window(&prog, &[], &one_byte, 0, 15),
        Err(OrchestratorError::MemoryCapacityExceeded {
            requested_words: 1,
            available_words: 0,
        })
    );

    // 4. Write EVM memory up to exact 2-word window boundary, then overrun to 3 words;
    //    verify calldata bytes at `[calldata_base, calldata_base + 33)` stay untouched.
    //    PUSH0; CALLDATALOAD; PUSH1 32; MSTORE; PUSH1 32; MLOAD; PUSH1 33; MSTORE; STOP
    let boundary_prog = compile_evm_bytecode(&[
        0x5f, 0x35, 0x60, 0x20, 0x52, 0x60, 0x20, 0x51, 0x60, 0x21, 0x52, 0x00,
    ])
    .unwrap();
    let calldata: Vec<u8> = (0x40u8..0x61).collect(); // 33 bytes
    let inputs = FrameInputs::default().with_calldata(calldata.clone());
    let partition_2w = FrameMemoryPartition::new(calldata.len() as u64, Some(64)).unwrap();

    // Gas before second MSTORE: PUSH0(2)+CALLDATALOAD(3)+PUSH1(3)+MSTORE(3+6)+PUSH1(3)+MLOAD(3)+PUSH1(3) = 26.
    // Second MSTORE needs 3 static + 3 dynamic = 6 -> 32 exact, 31 is OOG.
    let mut exec = RvemuExecutor::new().unwrap();
    exec.load_code(boundary_prog.machine_code()).unwrap();
    exec.write_memory(EXIT_PC, &EBREAK.to_le_bytes()).unwrap();
    crate::rv64::guest::initialize_guest_frame_state_with_partition(
        &mut exec,
        32,
        &inputs,
        partition_2w,
    )
    .unwrap();
    let (entry, body) = trace(
        &mut exec,
        &boundary_prog,
        ENTRY_PC,
        boundary_prog.termination_entry_pcs(),
        boundary_prog.instruction_limit(),
    );
    // Resource publisher is the last entry for a program with MSTORE/MLOAD and no RETURN.
    assert_eq!(
        entry,
        *boundary_prog.termination_entry_pcs().last().unwrap()
    );
    let _ = trace(
        &mut exec,
        &boundary_prog,
        entry,
        &[EXIT_PC],
        boundary_prog.instruction_limit() - body.len() as u64,
    );
    // Calldata bytes remain byte-exact untouched and immutable metadata intact.
    assert_eq!(
        read(&mut exec, partition_2w.calldata_base(), calldata.len()),
        calldata
    );
    assert_eq!(
        read(
            &mut exec,
            METADATA_REGION.start() + GUEST_METADATA_CALLER_OFFSET as u64,
            0x58,
        ),
        encode_frame_inputs_record(&inputs, partition_2w)
    );

    assert_eq!(
        execute_compiled_program_with_memory_window(&boundary_prog, &[], &inputs, 64, 32),
        Err(OrchestratorError::MemoryCapacityExceeded {
            requested_words: 3,
            available_words: 2,
        })
    );
    let short =
        execute_compiled_program_with_memory_window(&boundary_prog, &[], &inputs, 64, 31).unwrap();
    assert_eq!(
        short.guest_result().exception_code(),
        crate::compiler::OUT_OF_GAS_EXCEPTION_CODE
    );
}

fn memory_expansion_cost(words: u64) -> u64 {
    let words = u128::from(words);
    u64::try_from(3 * words + (words * words) / 512).expect("partition word cost fits u64")
}

#[test]
fn canonical_unwindowed_partition_enforces_calldata_boundary_and_isolation() {
    // End-to-end regression for the canonical unwindowed partition (`requested_memory_window = None`)
    // with nonempty calldata:
    //   Initial stack (bottom-to-top): [sentinel_word, offset]
    //   DUP1; SWAP2; SWAP1; MSTORE; MLOAD; PUSH0; CALLDATALOAD; STOP
    // Static gas through MSTORE = 3+3+3+3 = 12; remaining ops = 3+2+3 = 8 (total static = 20).
    let code = [0x80u8, 0x91, 0x90, 0x52, 0x51, 0x5f, 0x35, 0x00];
    let program = compile_evm_bytecode(&code).unwrap();
    let sentinel = U256::from_be_bytes(ASCENDING_VALUE);
    let aperture = UNASSIGNED_REGION.size();
    let total_words = aperture / 32;

    for (calldata, expected_reserved) in [
        (vec![0xa5u8], 32u64),
        ((0xa0u8..0xc1).collect::<Vec<_>>(), 64u64),
    ] {
        let inputs = FrameInputs::new(
            Address::from(CALLER_ADDR),
            U256::from_be_bytes(ASCENDING_VALUE),
        )
        .with_calldata(calldata.clone());
        let partition = FrameMemoryPartition::new(calldata.len() as u64, None).unwrap();
        let available_words = total_words - expected_reserved / 32;
        assert_eq!(partition.available_memory_words(), available_words);
        let max_memory_bytes = aperture - expected_reserved;
        assert_eq!(
            partition.calldata_base(),
            UNASSIGNED_REGION.start() + max_memory_bytes
        );

        let last_valid_offset = max_memory_bytes - 32;
        let first_calldata_offset = max_memory_bytes;
        let mut expected_cd0 = [0u8; 32];
        let copy_len = 32.min(calldata.len());
        expected_cd0[..copy_len].copy_from_slice(&calldata[..copy_len]);
        let expected_cd0 = U256::from_be_bytes(expected_cd0);

        // 1. Canonical unwindowed execution: MSTORE at the last available memory word succeeds,
        //    MLOAD reads back the sentinel, and CALLDATALOAD(0) still observes intact calldata.
        let exact_last_word_gas = 20 + memory_expansion_cost(available_words);
        let ok_exact = execute_compiled_program_with_frame_inputs(
            &program,
            &[sentinel, U256::from(last_valid_offset)],
            &inputs,
            exact_last_word_gas,
        )
        .unwrap();
        assert_eq!(
            ok_exact.guest_result().status(),
            GuestExecutionStatus::Normal
        );
        assert_eq!(ok_exact.guest_result().remaining_gas(), 0);
        assert_eq!(ok_exact.guest_result().stack(), &[sentinel, expected_cd0]);

        let ok_max = execute_guest_evm_bytecode_with_initial_stack_and_frame_inputs(
            &code,
            &[sentinel, U256::from(last_valid_offset)],
            &inputs,
            u64::MAX,
        )
        .unwrap();
        assert_eq!(ok_max.guest_result().status(), GuestExecutionStatus::Normal);
        assert_eq!(
            ok_max.guest_result().remaining_gas(),
            u64::MAX - exact_last_word_gas
        );
        assert_eq!(ok_max.guest_result().stack(), &[sentinel, expected_cd0]);

        // 2. Direct executor observation of the successful last-word MSTORE:
        //    bytes immediately below `calldata_base` equal `sentinel`, while
        //    `[calldata_base, calldata_base + calldata.len())` and trailing dirty
        //    padding remain completely untouched and active words == available_words.
        let trailing_len = (expected_reserved - calldata.len() as u64) as usize;
        let dirty_padding = vec![0xdd; trailing_len];
        let mut ok_exec = seeded_with_inputs(
            &program,
            &[sentinel, U256::from(last_valid_offset)],
            &inputs,
            u64::MAX,
        );
        if !dirty_padding.is_empty() {
            ok_exec
                .write_memory(
                    partition.calldata_base() + calldata.len() as u64,
                    &dirty_padding,
                )
                .unwrap();
        }
        let (ok_entry, ok_body) = trace(
            &mut ok_exec,
            &program,
            ENTRY_PC,
            program.termination_entry_pcs(),
            program.instruction_limit(),
        );
        assert_eq!(ok_entry, program.termination_entry_pcs()[0]);
        let _ = trace(
            &mut ok_exec,
            &program,
            ok_entry,
            &[EXIT_PC],
            program.instruction_limit() - ok_body.len() as u64,
        );
        assert_eq!(
            read(&mut ok_exec, partition.calldata_base() - 32, 32),
            ASCENDING_VALUE
        );
        assert_eq!(
            read(&mut ok_exec, partition.calldata_base(), calldata.len()),
            calldata
        );
        if !dirty_padding.is_empty() {
            assert_eq!(
                read(
                    &mut ok_exec,
                    partition.calldata_base() + calldata.len() as u64,
                    trailing_len,
                ),
                dirty_padding
            );
        }
        assert_eq!(metadata(&mut ok_exec, 0x38), available_words);
        assert_eq!(
            read(
                &mut ok_exec,
                METADATA_REGION.start() + GUEST_METADATA_CALLER_OFFSET as u64,
                0x58,
            ),
            encode_frame_inputs_record(&inputs, partition)
        );

        // 3. Canonical unwindowed execution: affordable MSTORE targeting the first
        //    reserved calldata word (both 1-byte overshoot and exact `calldata_base`
        //    word) returns the exact typed MemoryCapacityExceeded error; one gas short
        //    still resolves to EVM OutOfGas before the capacity check.
        let requested_words = available_words + 1;
        let min_affordable_overshoot_gas = 12 + memory_expansion_cost(requested_words);
        for overshoot_offset in [first_calldata_offset - 31, first_calldata_offset] {
            for gas in [min_affordable_overshoot_gas, u64::MAX] {
                assert_eq!(
                    execute_compiled_program_with_frame_inputs(
                        &program,
                        &[sentinel, U256::from(overshoot_offset)],
                        &inputs,
                        gas,
                    ),
                    Err(OrchestratorError::MemoryCapacityExceeded {
                        requested_words,
                        available_words,
                    })
                );
            }
            let oog = execute_compiled_program_with_frame_inputs(
                &program,
                &[sentinel, U256::from(overshoot_offset)],
                &inputs,
                min_affordable_overshoot_gas - 1,
            )
            .unwrap();
            assert_eq!(
                oog.guest_result().exception_code(),
                crate::compiler::OUT_OF_GAS_EXCEPTION_CODE
            );
            assert_eq!(oog.guest_result().remaining_gas(), 0);
        }

        // 4. Direct executor observation of the capacity stop targeting `calldata_base`:
        //    hits the verified resource publisher, leaves calldata and the preceding
        //    word untouched, preserves active words == 0, and preserves `[+0x58, +0xb0)`.
        let mut cap_exec = seeded_with_inputs(
            &program,
            &[sentinel, U256::from(first_calldata_offset)],
            &inputs,
            u64::MAX,
        );
        let (cap_entry, cap_body) = trace(
            &mut cap_exec,
            &program,
            ENTRY_PC,
            program.termination_entry_pcs(),
            program.instruction_limit(),
        );
        assert_eq!(cap_entry, *program.termination_entry_pcs().last().unwrap());
        let _ = trace(
            &mut cap_exec,
            &program,
            cap_entry,
            &[EXIT_PC],
            program.instruction_limit() - cap_body.len() as u64,
        );
        assert_eq!(
            metadata(&mut cap_exec, 0x30),
            (1u64 << 63) | requested_words
        );
        assert_eq!(metadata(&mut cap_exec, 0x38), 0);
        assert_eq!(
            read(&mut cap_exec, partition.calldata_base() - 32, 32),
            [0u8; 32]
        );
        assert_eq!(
            read(&mut cap_exec, partition.calldata_base(), calldata.len()),
            calldata
        );
        assert_eq!(
            read(
                &mut cap_exec,
                METADATA_REGION.start() + GUEST_METADATA_CALLER_OFFSET as u64,
                0x58,
            ),
            encode_frame_inputs_record(&inputs, partition)
        );
    }
}

#[test]
fn single_verified_image_reuses_across_all_four_frame_inputs_calldata_and_windows() {
    // Combine CALLER, CALLVALUE, CALLDATASIZE, CALLDATALOAD (offsets 0, 32, U256::MAX),
    // MSTORE, MLOAD, GAS, and RETURN in ONE compiled program:
    //   mem[0..32]   = CALLER
    //   mem[32..64]  = CALLVALUE
    //   mem[64..96]  = CALLDATASIZE
    //   mem[96..128] = CALLDATALOAD(0) + CALLDATALOAD(32) + CALLDATALOAD(U256::MAX)
    //   stack        = [MLOAD(96), GAS]
    //   RETURN(0, 128)
    let mut code = Vec::new();
    // CALLER -> mem[0..32]
    code.extend_from_slice(&[0x33, 0x5f, 0x52]);
    // CALLVALUE -> mem[32..64]
    code.extend_from_slice(&[0x34, 0x60, 0x20, 0x52]);
    // CALLDATASIZE -> mem[64..96]
    code.extend_from_slice(&[0x36, 0x60, 0x40, 0x52]);
    // CALLDATALOAD(0) + CALLDATALOAD(32) + CALLDATALOAD(U256::MAX) -> mem[96..128]
    code.extend_from_slice(&[0x5f, 0x35, 0x60, 0x20, 0x35, 0x01]);
    code.push(0x7f);
    code.extend_from_slice(&[0xff; 32]);
    code.extend_from_slice(&[0x35, 0x01, 0x60, 0x60, 0x52]);
    // MLOAD(96), GAS, RETURN(0, 128)
    code.extend_from_slice(&[0x60, 0x60, 0x51, 0x5a, 0x60, 0x80, 0x5f, 0xf3]);

    let program = compile_evm_bytecode(&code).unwrap();

    // Reuse the single verified image across non-empty, empty (after non-empty to
    // detect any cross-frame leakage), short-tail, multi-word calldata, and varying windows.
    let frames: &[(Address, U256, Vec<u8>, Option<u64>)] = &[
        (
            Address::from(CALLER_ADDR),
            U256::from_be_bytes(ASCENDING_VALUE),
            (1u8..=65).collect(),
            Some(128),
        ),
        (Address::ZERO, U256::ZERO, Vec::new(), None),
        (
            Address::repeat_byte(0x11),
            U256::from(1),
            vec![0xab],
            Some(160),
        ),
        (
            Address::repeat_byte(0x22),
            U256::from(2),
            (0x10u8..0x2f).collect(), // 31 bytes
            Some(129),                // unaligned 4-word window
        ),
        (
            Address::repeat_byte(0x33),
            U256::MAX,
            (0x20u8..0x40).collect(), // 32 bytes
            None,
        ),
        (
            Address::repeat_byte(0x44),
            U256::ONE << 192,
            (0x30u8..0x51).collect(), // 33 bytes
            Some(256),
        ),
    ];

    for (caller, value, calldata, window) in frames {
        let inputs = FrameInputs::new(*caller, *value).with_calldata(calldata.clone());
        let observed = match window {
            Some(w) => {
                execute_compiled_program_with_memory_window(&program, &[], &inputs, *w, 1_000)
                    .unwrap()
            }
            None => {
                execute_compiled_program_with_frame_inputs(&program, &[], &inputs, 1_000).unwrap()
            }
        };
        assert_eq!(observed.machine_code(), program.machine_code());
        let guest = observed.guest_result();
        assert_eq!(guest.status(), GuestExecutionStatus::Normal);
        assert_eq!(guest.return_data().len(), 128);

        let load_word = |offset: usize| {
            let mut buf = [0u8; 32];
            if offset < calldata.len() {
                let n = 32.min(calldata.len() - offset);
                buf[..n].copy_from_slice(&calldata[offset..offset + n]);
            }
            U256::from_be_bytes(buf)
        };
        let expected_sum = load_word(0).wrapping_add(load_word(32));
        let mut expected_out = Vec::with_capacity(128);
        expected_out.extend_from_slice(&caller_word(*caller).to_be_bytes::<32>());
        expected_out.extend_from_slice(&value.to_be_bytes::<32>());
        expected_out.extend_from_slice(&U256::from(calldata.len()).to_be_bytes::<32>());
        expected_out.extend_from_slice(&expected_sum.to_be_bytes::<32>());
        assert_eq!(guest.return_data(), expected_out.as_slice());
        assert_eq!(guest.stack()[0], expected_sum);
        // After GAS, PUSH1 128 (3) + PUSH0 (2) + RETURN (0) = 5 gas remain.
        assert_eq!(guest.stack()[1], U256::from(guest.remaining_gas() + 5));
    }
}
