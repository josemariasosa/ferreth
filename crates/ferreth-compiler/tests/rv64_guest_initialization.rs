use alloy_primitives::{Address, U256};
use ferreth_compiler::rv64::{
    executor::{IntegerRegister, Rv64Executor, RvemuExecutor},
    guest::{
        initialize_guest_frame_state, initialize_guest_state, write_evm_word, FrameInputs,
        GuestExecutionStatus, GuestMetadata, GUEST_METADATA_AVAILABLE_MEMORY_WORDS_OFFSET,
        GUEST_METADATA_CALLDATA_BASE_OFFSET, GUEST_METADATA_CALLDATA_LEN_OFFSET,
        GUEST_METADATA_CALLER_OFFSET, GUEST_METADATA_CALL_VALUE_OFFSET,
        GUEST_METADATA_ENCODED_SIZE,
    },
    memory::{
        evm_stack_depth, EVM_STACK_REGION, EVM_WORD_SIZE, EXIT_PC, METADATA_REGION,
        UNASSIGNED_REGION,
    },
};

fn initialized_executor() -> RvemuExecutor {
    let mut executor = RvemuExecutor::new().expect("initialize rvemu executor");
    initialize_guest_state(&mut executor, 0).expect("initialize EVM guest state");
    executor
}

#[test]
fn initialization_sets_empty_stack_registers_and_exact_running_metadata() {
    let mut executor = initialized_executor();
    let stack_base = EVM_STACK_REGION.start();

    assert_eq!(
        executor.read_register(IntegerRegister::EVM_STACK_BASE),
        stack_base
    );
    let s1 = executor.read_register(IntegerRegister::EVM_STACK_NEXT_FREE);
    assert_eq!(s1, stack_base);
    assert_eq!(evm_stack_depth(s1), Ok(0));

    let mut actual = [0; GUEST_METADATA_ENCODED_SIZE];
    executor
        .read_memory(METADATA_REGION.start(), &mut actual)
        .expect("read initial metadata");
    let expected = GuestMetadata::new(GuestExecutionStatus::Running, 0, stack_base, 0, 0, 0);
    assert_eq!(actual, expected.encode());

    let decoded = GuestMetadata::decode(&actual).expect("decode initial metadata");
    assert_eq!(decoded.status(), GuestExecutionStatus::Running);
    assert_eq!(decoded.exception_code(), 0);
    assert_eq!(decoded.final_s1(), stack_base);
}

#[test]
fn initialization_preserves_unrelated_native_sp() {
    let mut executor = RvemuExecutor::new().expect("initialize rvemu executor");
    let original_sp = 0xdead_beef_cafe_0000;
    executor.write_register(IntegerRegister::STACK_POINTER, original_sp);

    initialize_guest_state(&mut executor, 0).expect("initialize EVM guest state");

    assert_eq!(
        executor.read_register(IntegerRegister::STACK_POINTER),
        original_sp,
        "the current runtime has no native-stack requirement"
    );
}

#[test]
fn reinitialization_discards_logical_stack_liveness_and_restores_abi_state() {
    let mut executor = initialized_executor();
    let stack_base = EVM_STACK_REGION.start();

    // Simulate a reused executor: this stale slot must not become live after
    // initialization, and the initializer must not need to inspect or clear it.
    executor
        .write_memory(stack_base, &[0xa5; 32])
        .expect("write stale stack slot");
    executor.write_register(IntegerRegister::EVM_STACK_BASE, stack_base + 32);
    executor.write_register(IntegerRegister::EVM_STACK_NEXT_FREE, stack_base + 64);
    executor
        .write_memory(
            METADATA_REGION.start(),
            &[0xff; GUEST_METADATA_ENCODED_SIZE],
        )
        .expect("mutate metadata");

    initialize_guest_state(&mut executor, 0).expect("reinitialize EVM guest state");

    assert_eq!(
        executor.read_register(IntegerRegister::EVM_STACK_BASE),
        stack_base
    );
    let s1 = executor.read_register(IntegerRegister::EVM_STACK_NEXT_FREE);
    assert_eq!(s1, stack_base);
    assert_eq!(evm_stack_depth(s1), Ok(0));

    let mut metadata = [0; GUEST_METADATA_ENCODED_SIZE];
    executor
        .read_memory(METADATA_REGION.start(), &mut metadata)
        .expect("read reset metadata");
    assert_eq!(
        GuestMetadata::decode(&metadata),
        Ok(GuestMetadata::new(
            GuestExecutionStatus::Running,
            0,
            stack_base,
            0,
            0,
            0
        ))
    );
}

#[test]
fn initializes_frame_budget_before_execution() {
    let mut executor = RvemuExecutor::new().unwrap();
    let limit = 0x0123_4567_89ab_cdef;
    executor
        .write_memory(METADATA_REGION.start(), &[0xff; 4096])
        .unwrap();
    initialize_guest_state(&mut executor, limit).unwrap();
    let mut bytes = [0; 4096];
    executor
        .read_memory(METADATA_REGION.start(), &mut bytes)
        .unwrap();
    let mut expected = [0; 176];
    expected[0x10..0x18].copy_from_slice(&0x8010_1000_u64.to_le_bytes());
    expected[0x18..0x20].copy_from_slice(&[0xef, 0xcd, 0xab, 0x89, 0x67, 0x45, 0x23, 0x01]);
    expected[0x20..0x28].copy_from_slice(&[0xef, 0xcd, 0xab, 0x89, 0x67, 0x45, 0x23, 0x01]);
    expected[GUEST_METADATA_CALLDATA_LEN_OFFSET..GUEST_METADATA_CALLDATA_BASE_OFFSET]
        .copy_from_slice(&0u64.to_le_bytes());
    expected[GUEST_METADATA_CALLDATA_BASE_OFFSET..GUEST_METADATA_AVAILABLE_MEMORY_WORDS_OFFSET]
        .copy_from_slice(&UNASSIGNED_REGION.end().to_le_bytes());
    expected[GUEST_METADATA_AVAILABLE_MEMORY_WORDS_OFFSET..176]
        .copy_from_slice(&(UNASSIGNED_REGION.size() / EVM_WORD_SIZE).to_le_bytes());
    assert_eq!(&bytes[..176], expected.as_slice());
    assert_eq!(&bytes[176..], &[0xff; 4096 - 176]);
}

#[test]
fn initializes_explicit_frame_inputs_in_little_endian_limb_order() {
    let mut executor = RvemuExecutor::new().unwrap();
    executor
        .write_memory(METADATA_REGION.start(), &[0xff; 4096])
        .unwrap();
    let caller = Address::from([
        0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1d, 0x1e,
        0x1f, 0x20, 0x21, 0x22, 0x23,
    ]);
    let value = U256::from_be_bytes([
        0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f,
        0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1d, 0x1e,
        0x1f, 0x20,
    ]);
    let inputs = FrameInputs::new(caller, value);
    initialize_guest_frame_state(&mut executor, 42, &inputs).unwrap();

    let mut bytes = [0; 4096];
    executor
        .read_memory(METADATA_REGION.start(), &mut bytes)
        .unwrap();
    // Caller is zero-extended to 256 bits and encoded as four LE u64 limbs:
    // limb 0: 0x1c1d1e1f20212223, limb 1: 0x1415161718191a1b,
    // limb 2: 0x0000000010111213, limb 3: 0x0000000000000000.
    let caller_slice = &bytes[GUEST_METADATA_CALLER_OFFSET..GUEST_METADATA_CALL_VALUE_OFFSET];
    assert_eq!(
        &caller_slice[0..8],
        &0x1c1d_1e1f_2021_2223_u64.to_le_bytes()
    );
    assert_eq!(
        &caller_slice[8..16],
        &0x1415_1617_1819_1a1b_u64.to_le_bytes()
    );
    assert_eq!(
        &caller_slice[16..24],
        &0x0000_0000_1011_1213_u64.to_le_bytes()
    );
    assert_eq!(&caller_slice[24..32], &0u64.to_le_bytes());

    let value_slice = &bytes[GUEST_METADATA_CALL_VALUE_OFFSET..GUEST_METADATA_CALLDATA_LEN_OFFSET];
    assert_eq!(&value_slice[0..8], &0x191a_1b1c_1d1e_1f20_u64.to_le_bytes());
    assert_eq!(
        &value_slice[8..16],
        &0x1112_1314_1516_1718_u64.to_le_bytes()
    );
    assert_eq!(
        &value_slice[16..24],
        &0x090a_0b0c_0d0e_0f10_u64.to_le_bytes()
    );
    assert_eq!(
        &value_slice[24..32],
        &0x0102_0304_0506_0708_u64.to_le_bytes()
    );
    assert_eq!(&bytes[176..], &[0xff; 4096 - 176]);
}

#[test]
fn fresh_backing_is_zero_after_loading_code_and_initializing_guest_state() {
    let addresses = [0x8010_9000, 0x8010_903f, 0xbffe_ffff];
    {
        let mut previous = RvemuExecutor::new().unwrap();
        for address in addresses {
            previous.write_memory(address, &[0xa5]).unwrap();
        }
    }

    let program = ferreth_compiler::compiler::compile_evm_bytecode(&[0x00]).unwrap();
    let mut fresh = RvemuExecutor::new().unwrap();
    fresh.load_code(program.machine_code()).unwrap();
    fresh
        .write_memory(EXIT_PC, &0x0010_0073_u32.to_le_bytes())
        .unwrap();
    initialize_guest_state(&mut fresh, u64::MAX).unwrap();
    write_evm_word(&mut fresh, 1023, U256::MAX).unwrap();
    for address in addresses {
        let mut byte = [0xff];
        fresh.read_memory(address, &mut byte).unwrap();
        assert_eq!(byte, [0], "fresh backing at {address:#x}");
    }
}

#[test]
fn initializes_high_end_calldata_partition_without_touching_evm_memory() {
    let total_words = UNASSIGNED_REGION.size() / EVM_WORD_SIZE;
    for (len, expected_reserved) in [(1usize, 32u64), (31, 32), (32, 32), (33, 64), (65, 96)] {
        let calldata: Vec<u8> = (0..len)
            .map(|i| (i as u8).wrapping_mul(13).wrapping_add(7))
            .collect();
        let inputs = FrameInputs::default().with_calldata(calldata.clone());
        let expected_base = UNASSIGNED_REGION.end() - expected_reserved;
        let expected_words = total_words - expected_reserved / EVM_WORD_SIZE;

        let mut executor = RvemuExecutor::new().unwrap();
        initialize_guest_frame_state(&mut executor, 123, &inputs).unwrap();

        let mut meta = [0u8; 176];
        executor
            .read_memory(METADATA_REGION.start(), &mut meta)
            .unwrap();
        assert_eq!(
            &meta[GUEST_METADATA_CALLDATA_LEN_OFFSET..GUEST_METADATA_CALLDATA_BASE_OFFSET],
            &(len as u64).to_le_bytes()
        );
        assert_eq!(
            &meta
                [GUEST_METADATA_CALLDATA_BASE_OFFSET..GUEST_METADATA_AVAILABLE_MEMORY_WORDS_OFFSET],
            &expected_base.to_le_bytes()
        );
        assert_eq!(
            &meta[GUEST_METADATA_AVAILABLE_MEMORY_WORDS_OFFSET..176],
            &expected_words.to_le_bytes()
        );

        let mut observed_calldata = vec![0u8; len];
        executor
            .read_memory(expected_base, &mut observed_calldata)
            .unwrap();
        assert_eq!(observed_calldata, calldata);

        // EVM memory start and the word immediately below calldata_base stay zero.
        let mut word = [0xffu8; 32];
        executor
            .read_memory(UNASSIGNED_REGION.start(), &mut word)
            .unwrap();
        assert_eq!(word, [0u8; 32]);
        executor.read_memory(expected_base - 32, &mut word).unwrap();
        assert_eq!(word, [0u8; 32]);

        // Re-initializing with empty calldata restores full memory capacity and end base.
        initialize_guest_frame_state(&mut executor, 456, &FrameInputs::default()).unwrap();
        executor
            .read_memory(METADATA_REGION.start(), &mut meta)
            .unwrap();
        assert_eq!(
            &meta[GUEST_METADATA_CALLDATA_LEN_OFFSET..GUEST_METADATA_CALLDATA_BASE_OFFSET],
            &0u64.to_le_bytes()
        );
        assert_eq!(
            &meta
                [GUEST_METADATA_CALLDATA_BASE_OFFSET..GUEST_METADATA_AVAILABLE_MEMORY_WORDS_OFFSET],
            &UNASSIGNED_REGION.end().to_le_bytes()
        );
        assert_eq!(
            &meta[GUEST_METADATA_AVAILABLE_MEMORY_WORDS_OFFSET..176],
            &total_words.to_le_bytes()
        );
    }
}
