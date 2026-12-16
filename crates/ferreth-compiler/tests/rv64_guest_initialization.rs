use alloy_primitives::U256;
use ferreth_compiler::rv64::{
    executor::{IntegerRegister, Rv64Executor, RvemuExecutor},
    guest::{
        initialize_guest_state, write_evm_word, GuestExecutionStatus, GuestMetadata,
        GUEST_METADATA_ENCODED_SIZE,
    },
    memory::{evm_stack_depth, EVM_STACK_REGION, EXIT_PC, METADATA_REGION},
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
    let mut expected = [0; 88];
    expected[0x10..0x18].copy_from_slice(&0x8010_1000_u64.to_le_bytes());
    expected[0x18..0x20].copy_from_slice(&[0xef, 0xcd, 0xab, 0x89, 0x67, 0x45, 0x23, 0x01]);
    expected[0x20..0x28].copy_from_slice(&[0xef, 0xcd, 0xab, 0x89, 0x67, 0x45, 0x23, 0x01]);
    assert_eq!(&bytes[..88], expected.as_slice());
    assert_eq!(&bytes[88..], &[0xff; 4096 - 88]);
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
