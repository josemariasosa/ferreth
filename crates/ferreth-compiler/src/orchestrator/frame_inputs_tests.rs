use super::mstore_tests::{check_stack, metadata, read, trace};
use super::*;
use crate::rv64::{
    guest::{
        encode_frame_inputs_record, initialize_guest_frame_state, GuestExecutionStatus,
        GUEST_METADATA_CALLER_OFFSET,
    },
    memory::{EVM_WORD_SIZE, METADATA_REGION},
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
                UNASSIGNED_REGION.size(),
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
        encode_frame_inputs_record(&inputs, UNASSIGNED_REGION.size() / EVM_WORD_SIZE);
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
