use super::*;

#[test]
fn return_fields_reject_malformed_routes_and_ranges() {
    use GuestExecutionStatus::{GuestException, Normal};
    use GuestTerminalRoute::{Exception, Return, Stop};
    let fields = |values: [u64; 4]| {
        let mut bytes = [0; RETURN_FIELDS_SIZE];
        for (slot, value) in bytes.as_chunks_mut::<8>().0.iter_mut().zip(values) {
            slot.copy_from_slice(&value.to_le_bytes());
        }
        bytes
    };
    for (route, status, code, words, record) in [
        (Return, Normal, 0, 2, [0, 0, 0, 0]),
        (Return, Normal, 0, 2, [0, 2, 9, 0]),
        (Return, Normal, 0, 2, [1, 2, 32, 1]),
        (Return, Normal, 0, 2, [3, 2, 0, 1]),
        (Return, Normal, 0, 2, [2, 2, u64::MAX, 2]),
        (Return, Normal, 0, 2, [2, 2, 63, 2]),
        (Return, GuestException, 2, 2, [0, 2, 0, 0]),
        (Stop, Normal, 0, 2, [0, 2, 0, 0]),
        (Stop, Normal, 0, 2, [0, 1, 0, 1]),
        (Exception(2), GuestException, 3, 2, [0, 0, 0, 0]),
        (Exception(2), GuestException, 2, 2, [0, 2, 0, 0]),
        (Exception(2), GuestException, 2, 2, [0, 0, 1, 0]),
        (Return, Normal, 0, u64::MAX, [u64::MAX, 2, 0, 1]),
        (
            Return,
            Normal,
            0,
            u64::MAX / 32,
            [u64::MAX / 32, 2, u64::MAX - 33, 1],
        ),
    ] {
        assert!(
            matches!(
                validate_return_fields(&fields(record), route, status, code, words),
                Err(GuestMetadataError::InvalidReturnPublication { .. })
            ),
            "{route:?} {record:?}"
        );
    }
    assert_eq!(
        validate_return_fields(&fields([2, 2, 63, 1]), Return, Normal, 0, 2),
        Ok((
            Some(GuestSuccessReason::Return),
            Some((EVM_STACK_REGION.end() + 63, 1))
        ))
    );
    assert_eq!(
        validate_return_fields(&fields([2, 2, 0, 0]), Return, Normal, 0, 2),
        Ok((Some(GuestSuccessReason::Return), None))
    );
    assert_eq!(
        validate_return_fields(&fields([2, 0, 0, 0]), Exception(2), GuestException, 2, 2),
        Ok((None, None))
    );
    // This synthetic extent exceeds Vec's representation limit on either host
    // width. The small-window tests exercise realizable runtime records.
    let length = isize::MAX as u64 + 1;
    let words = length / 32;
    assert!(
        validate_return_fields(&fields([words, 2, 0, length]), Return, Normal, 0, words).is_err()
    );
}

#[test]
fn return_extraction_distinguishes_injected_allocation_and_partial_read_failure() {
    let address = EVM_STACK_REGION.end();
    assert_eq!(
        extract_return_data(
            address,
            3,
            |_, _| Err(()),
            |_, _| panic!("read after failed reserve")
        ),
        Err(GuestResultError::ReturnAllocation { length: 3 })
    );

    let fault = ExecutorError::MemoryAccess {
        address: address + 1,
        width: 1,
        description: "injected failure after writing the first byte".into(),
    };
    let reserve = |buffer: &mut Vec<u8>, size| buffer.try_reserve_exact(size).map_err(|_| ());
    assert_eq!(
        extract_return_data(address, 3, reserve, |read_address, bytes| {
            assert_eq!(read_address, address);
            assert_eq!(bytes, &[0; 3]);
            bytes[0] = 0x42;
            Err(fault.clone())
        }),
        Err(GuestResultError::ReturnRead {
            address,
            length: 3,
            error: fault.clone()
        })
    );
    assert_eq!(
        extract_return_data(address, 3, reserve, |_, bytes| {
            bytes.copy_from_slice(&[0, 0x42, 0xff]);
            Ok(())
        })
        .unwrap(),
        [0, 0x42, 0xff]
    );
}

#[test]
fn return_verified_reader_keeps_metadata_and_output_read_failures_distinct() {
    use crate::rv64::memory::EXIT_PC;
    use crate::{compiler::compile_evm_bytecode, rv64::executor::RvemuExecutor};

    struct FaultingReader<'a> {
        executor: &'a mut RvemuExecutor,
        fault_address: u64,
    }

    impl Rv64Executor for FaultingReader<'_> {
        fn read_memory(&mut self, address: u64, bytes: &mut [u8]) -> Result<(), ExecutorError> {
            if address == self.fault_address {
                bytes[0] = 0x42;
                return Err(ExecutorError::MemoryOutOfRange {
                    address,
                    width: bytes.len(),
                });
            }
            self.executor.read_memory(address, bytes)
        }

        fn read_register(&mut self, register: IntegerRegister) -> u64 {
            self.executor.read_register(register)
        }

        fn load_code(&mut self, _: &[u8]) -> Result<(), ExecutorError> {
            unreachable!()
        }
        fn write_memory(&mut self, _: u64, _: &[u8]) -> Result<(), ExecutorError> {
            unreachable!()
        }
        fn write_register(&mut self, _: IntegerRegister, _: u64) {
            unreachable!()
        }
        fn execute(&mut self, _: u64, _: u64, _: u64) -> Result<ExecutionReport, ExecutorError> {
            unreachable!()
        }
        fn execute_until(
            &mut self,
            _: u64,
            _: &[u64],
            _: u64,
        ) -> Result<ExecutionReport, ExecutorError> {
            unreachable!()
        }
    }

    let code = compile_evm_bytecode(&[0x60, 2, 0x5f, 0xf3]).unwrap();
    let mut executor = RvemuExecutor::new().unwrap();
    executor.load_code(code.machine_code()).unwrap();
    let default_inputs = FrameInputs::default();
    let partition = FrameMemoryPartition::new(0, Some(2 * EVM_WORD_SIZE)).unwrap();
    initialize_guest_frame_state_with_partition(&mut executor, 8, &default_inputs, partition)
        .unwrap();
    let limit = code.instruction_limit();
    let body = executor
        .execute_until(code.entry_pc(), code.termination_entry_pcs(), limit)
        .unwrap();
    let terminal = executor
        .execute(body.exit_pc, EXIT_PC, limit - body.executed_instructions)
        .unwrap();

    let metadata = METADATA_REGION.start() + ACTIVE_WORDS_OFFSET as u64;
    let output = EVM_STACK_REGION.end();
    for (address, width) in [(metadata, RETURN_FIELDS_SIZE), (output, 2)] {
        let mut reader = FaultingReader {
            executor: &mut executor,
            fault_address: address,
        };
        let fault = ExecutorError::MemoryOutOfRange { address, width };
        let expected = if address == metadata {
            GuestResultError::Executor(fault)
        } else {
            GuestResultError::ReturnRead {
                address,
                length: width,
                error: fault,
            }
        };
        assert_eq!(
            read_verified_guest_result(
                &mut reader,
                &terminal,
                8,
                GuestTerminalRoute::Return,
                partition,
                &default_inputs,
            ),
            Err(expected)
        );
    }

    // Mutating any byte in the immutable frame-input metadata block must be rejected.
    executor
        .write_memory(
            METADATA_REGION.start() + GUEST_METADATA_CALLER_OFFSET as u64,
            &[0x01],
        )
        .unwrap();
    assert_eq!(
        read_verified_guest_result(
            &mut executor,
            &terminal,
            8,
            GuestTerminalRoute::Return,
            partition,
            &default_inputs,
        ),
        Err(GuestMetadataError::FrameInputsMutated.into())
    );
}
