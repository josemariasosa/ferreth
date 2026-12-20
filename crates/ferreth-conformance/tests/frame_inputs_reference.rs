//! Direct Cancun REVM reference vectors and Ferreth differential conformance
//! for all four Frame Input opcodes: CALLER (0x33), CALLVALUE (0x34),
//! CALLDATALOAD (0x35), and CALLDATASIZE (0x36).
//!
//! Pins raw direct-frame REVM 43.0.3 / interpreter 43.0.2 behavior and verifies
//! Ferreth's compiled RV64 execution against it under the ADR-002 charge-first
//! and settled-gas conformance policy.

use ferreth_compiler::{
    DecodeError,
    compiler::{
        CompileError, OUT_OF_GAS_EXCEPTION_CODE, PROVISIONAL_STACK_OVERFLOW_EXCEPTION_CODE,
        PROVISIONAL_STACK_UNDERFLOW_EXCEPTION_CODE, compile_evm_bytecode,
    },
    decode_detailed,
    orchestrator::{
        OrchestratorError, execute_compiled_program_with_frame_inputs,
        execute_compiled_program_with_memory_window, execute_guest_evm_bytecode,
        execute_guest_evm_bytecode_with_frame_inputs,
        execute_guest_evm_bytecode_with_initial_stack_and_frame_inputs,
    },
    rv64::{
        guest::{FrameInputs, GuestExecutionStatus, GuestSuccessReason},
        memory::{LayoutError, UNASSIGNED_REGION},
    },
};
use revm::{
    interpreter::{InstructionResult, InstructionResult::*, interpreter_types::Jumps},
    primitives::{Address, Bytes, U256, hex},
};

#[path = "support/revm_frame.rs"]
mod revm_frame;
use revm_frame::{CancunFrameInputs, run_cancun_frame_with_inputs};

const CALLER_LEADING_ZERO: [u8; 20] = [
    0x00, 0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e,
    0x0f, 0x10, 0x11, 0x12,
];
const CALLER_FULL: [u8; 20] = [
    0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1d, 0x1e, 0x1f,
    0x20, 0x21, 0x22, 0x23,
];
const DISTINCT_ORIGIN: [u8; 20] = [0xaa; 20];
const ASCENDING_WORD: [u8; 32] = [
    0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f, 0x10,
    0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1d, 0x1e, 0x1f, 0x20,
];

fn address_to_u256(address: Address) -> U256 {
    let mut word = [0u8; 32];
    word[12..].copy_from_slice(address.as_slice());
    U256::from_be_bytes(word)
}

fn ferreth_inputs(inputs: &CancunFrameInputs) -> FrameInputs {
    FrameInputs::new(inputs.caller, inputs.call_value).with_calldata(inputs.calldata.to_vec())
}

/// Independent specification oracle for CALLDATALOAD: big-endian 32-byte slice
/// starting at full-width `offset`, right-padded with zeros past `calldata.len()`.
fn expected_calldataload(calldata: &[u8], offset: U256) -> U256 {
    let Ok(start) = usize::try_from(offset) else {
        return U256::ZERO;
    };
    if start >= calldata.len() {
        return U256::ZERO;
    }
    let mut word = [0u8; 32];
    let count = 32.min(calldata.len() - start);
    word[..count].copy_from_slice(&calldata[start..start + count]);
    U256::from_be_bytes(word)
}

fn patterned_calldata(len: usize) -> Vec<u8> {
    (0..len)
        .map(|i| {
            let v = ((i * 37 + 1) % 251) as u8;
            if v == 0 { 0xff } else { v }
        })
        .collect()
}

fn settled_remaining(result: InstructionResult, raw_remaining: u64) -> u64 {
    if result.is_ok() { raw_remaining } else { 0 }
}

fn assert_ferreth_matches_revm(
    id: &str,
    code: &[u8],
    initial_stack: &[U256],
    inputs: &CancunFrameInputs,
    limit: u64,
    expected_failure_stack: Option<&[U256]>,
) {
    let (interp, raw) = run_cancun_frame_with_inputs(id, code, initial_stack, inputs, limit)
        .expect("direct Cancun REVM frame");
    let observed = execute_guest_evm_bytecode_with_initial_stack_and_frame_inputs(
        code,
        initial_stack,
        &ferreth_inputs(inputs),
        limit,
    )
    .expect("verified Ferreth RV64 frame");
    let guest = observed.guest_result();

    let settled = settled_remaining(raw.result, raw.gas.remaining());
    let (reason, exception_code) = match raw.result {
        Stop => (Some(GuestSuccessReason::Stop), 0),
        Return => (Some(GuestSuccessReason::Return), 0),
        OutOfGas => (None, OUT_OF_GAS_EXCEPTION_CODE),
        StackOverflow => (None, PROVISIONAL_STACK_OVERFLOW_EXCEPTION_CODE),
        StackUnderflow => (None, PROVISIONAL_STACK_UNDERFLOW_EXCEPTION_CODE),
        other => panic!("{id}: unexpected REVM disposition {other:?}"),
    };

    assert_eq!(guest.success_reason(), reason, "{id} success reason");
    assert_eq!(guest.exception_code(), exception_code, "{id} exception");
    assert_eq!(guest.gas_limit(), limit, "{id} gas limit");
    assert_eq!(guest.remaining_gas(), settled, "{id} settled remaining gas");
    assert_eq!(guest.gas_used(), limit - settled, "{id} gross gas used");
    assert_eq!(
        guest.return_data(),
        raw.output.as_ref(),
        "{id} exact return data"
    );

    if reason.is_some() {
        assert_eq!(guest.status(), GuestExecutionStatus::Normal, "{id} status");
        assert_eq!(
            guest.stack(),
            interp.stack.data().as_slice(),
            "{id} successful final stack"
        );
    } else {
        assert_eq!(
            guest.status(),
            GuestExecutionStatus::GuestException,
            "{id} status"
        );
        if let Some(preserved) = expected_failure_stack {
            assert_eq!(guest.stack(), preserved, "{id} preserved failure stack");
        }
    }
}

#[test]
fn ferreth_increment3_admits_all_four_frame_inputs_while_rejecting_calldatacopy() {
    // CALLER (0x33), CALLVALUE (0x34), CALLDATALOAD (0x35), and CALLDATASIZE (0x36) are admitted.
    for code in [
        &[0x33u8, 0x00][..],
        &[0x34, 0x00][..],
        &[0x35, 0x00][..],
        &[0x36, 0x00][..],
        &[0x33, 0x34, 0x36, 0x5f, 0x35, 0x00][..],
    ] {
        assert!(decode_detailed(code).is_ok());
        assert!(compile_evm_bytecode(code).is_ok());
    }

    // CALLDATACOPY (0x37) remains out of scope.
    let deferred: &[(&str, &[u8], usize, u8)] = &[
        ("calldatacopy-at-0", &[0x37, 0x00], 0, 0x37),
        (
            "calldatacopy-after-calldatasize",
            &[0x36, 0x37, 0x00],
            1,
            0x37,
        ),
        (
            "calldatacopy-after-push32",
            &[&[0x7f][..], &ASCENDING_WORD[..], &[0x37, 0x00][..]].concat(),
            33,
            0x37,
        ),
    ];
    for &(id, bytecode, expected_offset, expected_opcode) in deferred {
        let decode_err = decode_detailed(bytecode).expect_err(id);
        assert_eq!(
            decode_err,
            DecodeError::UnsupportedOpcode {
                offset: expected_offset,
                opcode: expected_opcode,
            },
            "{id} decode error"
        );
        let compile_err = compile_evm_bytecode(bytecode).expect_err(id);
        assert_eq!(
            compile_err,
            CompileError::Decode(DecodeError::UnsupportedOpcode {
                offset: expected_offset,
                opcode: expected_opcode,
            }),
            "{id} compile error"
        );
    }

    // STOP and RETURN continue to cut decoding before trailing unsupported bytes.
    assert!(compile_evm_bytecode(&[0x00, 0x37]).is_ok());
    assert!(compile_evm_bytecode(&[0x5f, 0x5f, 0xf3, 0x37]).is_ok());
}

#[test]
fn revm_caller_reference_values_origin_isolation_gas_and_stack_bounds() {
    let origin = Address::from(DISTINCT_ORIGIN);

    // 1. Caller values with distinct nonzero tx.origin.
    for (id, caller) in [
        ("caller-zero-with-nonzero-origin", Address::ZERO),
        ("caller-leading-zero", Address::from(CALLER_LEADING_ZERO)),
        ("caller-full-20-bytes", Address::from(CALLER_FULL)),
    ] {
        let inputs = CancunFrameInputs {
            caller,
            origin,
            ..Default::default()
        };
        // Also check ORIGIN (0x32) alongside CALLER (0x33) in REVM to confirm
        // the harness genuinely threads origin separately from caller.
        let (interp, raw) =
            run_cancun_frame_with_inputs(id, &[0x32, 0x33, 0x00], &[], &inputs, 10).unwrap();
        assert_eq!(raw.result, Stop, "{id}");
        assert_eq!(raw.gas.remaining(), 6, "{id} remaining gas");
        assert_eq!(interp.memory.len(), 0, "{id} zero memory expansion");
        assert_eq!(raw.gas.memory().words_num, 0, "{id} zero memory words");
        assert_eq!(
            interp.stack.data(),
            &[address_to_u256(origin), address_to_u256(caller)],
            "{id} origin vs caller"
        );

        // CALLER alone followed by GAS and STOP — differential REVM vs Ferreth.
        let (interp, raw) =
            run_cancun_frame_with_inputs(id, &[0x33, 0x5a, 0x00], &[], &inputs, 10).unwrap();
        assert_eq!(raw.result, Stop, "{id} gas successor");
        assert_eq!(raw.gas.remaining(), 6, "{id} remaining gas");
        assert_eq!(interp.bytecode.pc(), 3, "{id} pc");
        assert_eq!(
            interp.stack.data(),
            &[address_to_u256(caller), U256::from(6)],
            "{id} caller + gas"
        );
        assert_ferreth_matches_revm(id, &[0x33, 0x5a, 0x00], &[], &inputs, 10, None);
    }

    // 2. Exact gas boundaries (0, 1, 2, 3, u64::MAX) — differential REVM vs Ferreth.
    let inputs = CancunFrameInputs {
        caller: Address::from(CALLER_FULL),
        origin,
        ..Default::default()
    };
    let expected_word = address_to_u256(inputs.caller);
    for (gas, expected_res, expected_raw_rem, expected_stack) in [
        (0u64, OutOfGas, 0u64, vec![]),
        (1, OutOfGas, 0, vec![]),
        (2, Stop, 0, vec![expected_word]),
        (3, Stop, 1, vec![expected_word]),
        (u64::MAX, Stop, u64::MAX - 2, vec![expected_word]),
    ] {
        let (interp, raw) =
            run_cancun_frame_with_inputs("caller-gas", &[0x33, 0x00], &[], &inputs, gas).unwrap();
        assert_eq!(raw.result, expected_res, "CALLER gas={gas}");
        assert_eq!(raw.gas.remaining(), expected_raw_rem, "CALLER gas={gas}");
        assert_eq!(interp.stack.data(), expected_stack.as_slice());
        assert_eq!(interp.memory.len(), 0);
        assert_ferreth_matches_revm(
            &format!("caller-gas-{gas}"),
            &[0x33, 0x00],
            &[],
            &inputs,
            gas,
            Some(&[]),
        );
    }

    // 3. Stack capacity boundaries: depth 1023 succeeds, depth 1024 overflows after charge.
    let stack_1023: Vec<_> = (0..1023).map(U256::from).collect();
    let (interp, raw) =
        run_cancun_frame_with_inputs("caller-1023", &[0x33, 0x00], &stack_1023, &inputs, 2)
            .unwrap();
    assert_eq!(raw.result, Stop);
    assert_eq!(raw.gas.remaining(), 0);
    assert_eq!(interp.stack.len(), 1024);
    assert_eq!(interp.stack.data()[1023], expected_word);
    assert_ferreth_matches_revm("caller-1023", &[0x33, 0x00], &stack_1023, &inputs, 2, None);

    let stack_1024: Vec<_> = (0..1024).map(U256::from).collect();
    for (gas, expected_res, expected_raw_rem) in [
        (1u64, OutOfGas, 0u64),
        (2, StackOverflow, 0),
        (10, StackOverflow, 8),
    ] {
        let (interp, raw) =
            run_cancun_frame_with_inputs("caller-1024", &[0x33, 0x00], &stack_1024, &inputs, gas)
                .unwrap();
        assert_eq!(raw.result, expected_res, "CALLER depth=1024 gas={gas}");
        assert_eq!(
            raw.gas.remaining(),
            expected_raw_rem,
            "CALLER depth=1024 gas={gas}"
        );
        assert_eq!(interp.stack.data(), stack_1024.as_slice());
        assert_eq!(interp.memory.len(), 0);
        assert_ferreth_matches_revm(
            &format!("caller-1024-gas-{gas}"),
            &[0x33, 0x00],
            &stack_1024,
            &inputs,
            gas,
            Some(&stack_1024),
        );
    }
}

#[test]
fn revm_callvalue_reference_values_gas_and_stack_bounds() {
    let ascending = U256::from_be_bytes(ASCENDING_WORD);
    for (id, value) in [
        ("value-zero", U256::ZERO),
        ("value-one", U256::ONE),
        ("value-u64-max", U256::from(u64::MAX)),
        ("value-limb1", U256::ONE << 64),
        ("value-limb2", U256::ONE << 128),
        ("value-limb3", U256::ONE << 192),
        ("value-ascending", ascending),
        ("value-max", U256::MAX),
    ] {
        let inputs = CancunFrameInputs {
            call_value: value,
            ..Default::default()
        };
        let (interp, raw) =
            run_cancun_frame_with_inputs(id, &[0x34, 0x5a, 0x00], &[], &inputs, 10).unwrap();
        assert_eq!(raw.result, Stop, "{id}");
        assert_eq!(raw.gas.remaining(), 6, "{id}");
        assert_eq!(interp.memory.len(), 0, "{id}");
        assert_eq!(interp.stack.data(), &[value, U256::from(6)], "{id}");
        assert_ferreth_matches_revm(id, &[0x34, 0x5a, 0x00], &[], &inputs, 10, None);
    }

    let inputs = CancunFrameInputs {
        call_value: ascending,
        ..Default::default()
    };
    for (gas, expected_res, expected_raw_rem) in [
        (0u64, OutOfGas, 0u64),
        (1, OutOfGas, 0),
        (2, Stop, 0),
        (3, Stop, 1),
        (u64::MAX, Stop, u64::MAX - 2),
    ] {
        let (interp, raw) =
            run_cancun_frame_with_inputs("callvalue-gas", &[0x34, 0x00], &[], &inputs, gas)
                .unwrap();
        assert_eq!(raw.result, expected_res, "CALLVALUE gas={gas}");
        assert_eq!(raw.gas.remaining(), expected_raw_rem, "CALLVALUE gas={gas}");
        if expected_res.is_ok() {
            assert_eq!(interp.stack.data(), &[ascending]);
        } else {
            assert!(interp.stack.is_empty());
        }
        assert_eq!(interp.memory.len(), 0);
        assert_ferreth_matches_revm(
            &format!("callvalue-gas-{gas}"),
            &[0x34, 0x00],
            &[],
            &inputs,
            gas,
            Some(&[]),
        );
    }

    let stack_1023: Vec<_> = (0..1023).map(U256::from).collect();
    let (interp, raw) =
        run_cancun_frame_with_inputs("callvalue-1023", &[0x34, 0x00], &stack_1023, &inputs, 2)
            .unwrap();
    assert_eq!(raw.result, Stop);
    assert_eq!(interp.stack.len(), 1024);
    assert_eq!(interp.stack.data()[1023], ascending);
    assert_ferreth_matches_revm(
        "callvalue-1023",
        &[0x34, 0x00],
        &stack_1023,
        &inputs,
        2,
        None,
    );

    let stack_1024: Vec<_> = (0..1024).map(U256::from).collect();
    for (gas, expected_res, expected_raw_rem) in [
        (1u64, OutOfGas, 0u64),
        (2, StackOverflow, 0),
        (10, StackOverflow, 8),
    ] {
        let (_, raw) = run_cancun_frame_with_inputs(
            "callvalue-1024",
            &[0x34, 0x00],
            &stack_1024,
            &inputs,
            gas,
        )
        .unwrap();
        assert_eq!(raw.result, expected_res, "CALLVALUE depth=1024 gas={gas}");
        assert_eq!(raw.gas.remaining(), expected_raw_rem);
        assert_ferreth_matches_revm(
            &format!("callvalue-1024-gas-{gas}"),
            &[0x34, 0x00],
            &stack_1024,
            &inputs,
            gas,
            Some(&stack_1024),
        );
    }
}

#[test]
fn ferreth_increment1_caller_and_callvalue_compose_with_memory_word_and_return() {
    // Straight-line Increment 1 program (no calldata opcodes, no jumps):
    //   33       CALLER      (2)   -> [caller]
    //   34       CALLVALUE   (2)   -> [caller, value]
    //   01       ADD         (3)   -> [sum]
    //   5f       PUSH0       (2)   -> [sum, 0]
    //   52       MSTORE      (3+3) -> [], mem[0..32] = sum
    //   5f       PUSH0       (2)   -> [0]
    //   51       MLOAD       (3)   -> [sum]
    //   33       CALLER      (2)   -> [sum, caller]
    //   14       EQ          (3)   -> [sum == caller] (0 for nonzero value, 1 for zero value)
    //   5a       GAS         (2)   -> [eq, rem]
    //   60 20    PUSH1 32    (3)   -> [eq, rem, 32]
    //   5f       PUSH0       (2)   -> [eq, rem, 32, 0]
    //   f3       RETURN      (0)   -> output = mem[0..32], stack = [eq, rem]
    // Total exact gas: 2+2+3+2+6+2+3+2+3+2+3+2+0 = 32.
    let code = hex::decode("3334015f525f5133145a60205ff3").unwrap();
    let compiled = compile_evm_bytecode(&code).unwrap();

    for (id, caller, call_value) in [
        (
            "inc1-compose-nonzero",
            Address::from(CALLER_FULL),
            U256::from_be_bytes(ASCENDING_WORD),
        ),
        (
            "inc1-compose-zero-value",
            Address::from(CALLER_LEADING_ZERO),
            U256::ZERO,
        ),
        ("inc1-compose-default", Address::ZERO, U256::ZERO),
    ] {
        let inputs = CancunFrameInputs {
            caller,
            origin: Address::from(DISTINCT_ORIGIN),
            call_value,
            calldata: Bytes::new(),
        };
        assert_ferreth_matches_revm(id, &code, &[], &inputs, 32, None);

        // Reuse the exact compiled program across distinct inputs and verify parity.
        let reused = execute_compiled_program_with_frame_inputs(
            &compiled,
            &[],
            &ferreth_inputs(&inputs),
            32,
        )
        .unwrap();
        let expected_sum = address_to_u256(caller).wrapping_add(call_value);
        assert_eq!(
            reused.guest_result().return_data(),
            expected_sum.to_be_bytes::<32>().as_slice(),
            "{id} reused output"
        );

        // One gas short fails on final PUSH0 before RETURN with preserved stack [eq, 4, 32].
        let eq_flag = U256::from(u64::from(call_value.is_zero()));
        assert_ferreth_matches_revm(
            &format!("{id}-short"),
            &code,
            &[],
            &inputs,
            31,
            Some(&[eq_flag, U256::from(4), U256::from(32)]),
        );
    }

    // Legacy execute_guest_evm_bytecode uses default zero FrameInputs.
    let legacy = execute_guest_evm_bytecode(&code, 32).unwrap();
    let explicit_zero =
        execute_guest_evm_bytecode_with_frame_inputs(&code, &FrameInputs::default(), 32).unwrap();
    assert_eq!(legacy, explicit_zero);
}

#[test]
fn revm_and_ferreth_reuse_one_verified_image_across_memory_capacities() {
    // Store CALLER at offset 0 (1 word), store CALLVALUE at offset 32 (2 words),
    // MLOAD word at offset 16 (2 words, reuse), RETURN 64 bytes at offset 0.
    // Exact gas: CALLER(2)+PUSH0(2)+MSTORE(3+3) + CALLVALUE(2)+PUSH1(3)+MSTORE(3+3)
    //          + PUSH1(3)+MLOAD(3) + PUSH1(3)+PUSH0(2)+RETURN(0) = 32.
    let code = hex::decode("335f523460205260105160405ff3").unwrap();
    let compiled = compile_evm_bytecode(&code).unwrap();
    let inputs = CancunFrameInputs {
        caller: Address::from(CALLER_FULL),
        origin: Address::from(DISTINCT_ORIGIN),
        call_value: U256::from_be_bytes(ASCENDING_WORD),
        calldata: Bytes::new(),
    };
    let finputs = ferreth_inputs(&inputs);
    let (interp, raw) = run_cancun_frame_with_inputs("reuse-cap", &code, &[], &inputs, 32).unwrap();
    assert_eq!(raw.result, Return);
    assert_eq!(raw.gas.remaining(), 0);
    assert_eq!(interp.memory.len(), 64);

    // 1. Sufficient windows (64B, unaligned 65B, 96B, canonical) all match REVM using the same image.
    for window in [64u64, 65, 96, UNASSIGNED_REGION.size()] {
        let observed =
            execute_compiled_program_with_memory_window(&compiled, &[], &finputs, window, 32)
                .unwrap();
        let guest = observed.guest_result();
        assert_eq!(observed.machine_code(), compiled.machine_code());
        assert_eq!(guest.success_reason(), Some(GuestSuccessReason::Return));
        assert_eq!(guest.remaining_gas(), 0);
        assert_eq!(guest.stack(), interp.stack.data().as_slice());
        assert_eq!(guest.return_data(), raw.output.as_ref());
    }

    // 2. Insufficient windows produce typed MemoryCapacityExceeded when affordable.
    for (window, expected_req, expected_avail) in
        [(0u64, 1u64, 0u64), (31, 1, 0), (32, 2, 1), (63, 2, 1)]
    {
        assert_eq!(
            execute_compiled_program_with_memory_window(&compiled, &[], &finputs, window, 32),
            Err(OrchestratorError::MemoryCapacityExceeded {
                requested_words: expected_req,
                available_words: expected_avail,
            })
        );
    }

    // 3. Affordability precedes capacity: 1 gas short of the second MSTORE (gas 20) is EVM OOG
    //    on a 1-word window (32B), matching REVM's MemoryOOG settlement to zero.
    let (_, short_raw) =
        run_cancun_frame_with_inputs("reuse-cap-short", &code, &[], &inputs, 20).unwrap();
    assert_eq!(short_raw.result, MemoryOOG);
    let short_ferreth =
        execute_compiled_program_with_memory_window(&compiled, &[], &finputs, 32, 20).unwrap();
    assert_eq!(
        short_ferreth.guest_result().status(),
        GuestExecutionStatus::GuestException
    );
    assert_eq!(
        short_ferreth.guest_result().exception_code(),
        OUT_OF_GAS_EXCEPTION_CODE
    );
    assert_eq!(short_ferreth.guest_result().remaining_gas(), 0);

    // 4. Oversize window is rejected as a host layout error before execution.
    assert_eq!(
        execute_compiled_program_with_memory_window(
            &compiled,
            &[],
            &finputs,
            UNASSIGNED_REGION.size() + 1,
            32,
        ),
        Err(OrchestratorError::Layout(
            LayoutError::EvmMemoryWindowTooLarge {
                byte_len: UNASSIGNED_REGION.size() + 1,
            }
        ))
    );
}

#[test]
fn revm_calldatasize_reference_lengths_gas_and_stack_bounds() {
    for len in [0usize, 1, 31, 32, 33, 64, 65, 100] {
        let inputs = CancunFrameInputs {
            calldata: Bytes::from(patterned_calldata(len)),
            ..Default::default()
        };
        let (interp, raw) = run_cancun_frame_with_inputs(
            &format!("calldatasize-len-{len}"),
            &[0x36, 0x5a, 0x00],
            &[],
            &inputs,
            10,
        )
        .unwrap();
        assert_eq!(raw.result, Stop, "len={len}");
        assert_eq!(raw.gas.remaining(), 6, "len={len}");
        assert_eq!(interp.memory.len(), 0, "len={len}");
        assert_eq!(
            interp.stack.data(),
            &[U256::from(len), U256::from(6)],
            "len={len}"
        );
        assert_ferreth_matches_revm(
            &format!("calldatasize-len-{len}"),
            &[0x36, 0x5a, 0x00],
            &[],
            &inputs,
            10,
            None,
        );
    }

    let inputs = CancunFrameInputs {
        calldata: Bytes::from(patterned_calldata(33)),
        ..Default::default()
    };
    for (gas, expected_res, expected_raw_rem) in [
        (0u64, OutOfGas, 0u64),
        (1, OutOfGas, 0),
        (2, Stop, 0),
        (3, Stop, 1),
        (u64::MAX, Stop, u64::MAX - 2),
    ] {
        let (interp, raw) =
            run_cancun_frame_with_inputs("calldatasize-gas", &[0x36, 0x00], &[], &inputs, gas)
                .unwrap();
        assert_eq!(raw.result, expected_res, "CALLDATASIZE gas={gas}");
        assert_eq!(
            raw.gas.remaining(),
            expected_raw_rem,
            "CALLDATASIZE gas={gas}"
        );
        if expected_res.is_ok() {
            assert_eq!(interp.stack.data(), &[U256::from(33)]);
        } else {
            assert!(interp.stack.is_empty());
        }
        assert_eq!(interp.memory.len(), 0);
        assert_ferreth_matches_revm(
            &format!("calldatasize-gas-{gas}"),
            &[0x36, 0x00],
            &[],
            &inputs,
            gas,
            Some(&[]),
        );
    }

    let stack_1023: Vec<_> = (0..1023).map(U256::from).collect();
    assert_ferreth_matches_revm(
        "calldatasize-1023",
        &[0x36, 0x00],
        &stack_1023,
        &inputs,
        2,
        None,
    );

    let stack_1024: Vec<_> = (0..1024).map(U256::from).collect();
    for (gas, expected_res, expected_raw_rem) in [
        (1u64, OutOfGas, 0u64),
        (2, StackOverflow, 0),
        (10, StackOverflow, 8),
    ] {
        let (_, raw) = run_cancun_frame_with_inputs(
            "calldatasize-1024",
            &[0x36, 0x00],
            &stack_1024,
            &inputs,
            gas,
        )
        .unwrap();
        assert_eq!(raw.result, expected_res);
        assert_eq!(raw.gas.remaining(), expected_raw_rem);
        assert_ferreth_matches_revm(
            &format!("calldatasize-1024-gas-{gas}"),
            &[0x36, 0x00],
            &stack_1024,
            &inputs,
            gas,
            Some(&stack_1024),
        );
    }
}

#[test]
fn revm_calldataload_reference_offsets_short_tails_full_width_and_stack_bounds() {
    // 1. Empty calldata across boundary and full-width offsets.
    let empty_inputs = CancunFrameInputs::default();
    let extreme_offsets = [
        U256::ZERO,
        U256::ONE,
        U256::from(31),
        U256::from(32),
        U256::from(u64::MAX),
        U256::ONE << 64,
        U256::ONE << 128,
        U256::ONE << 192,
        U256::MAX,
    ];
    for offset in extreme_offsets {
        let (interp, raw) = run_cancun_frame_with_inputs(
            "calldataload-empty",
            &[0x35, 0x00],
            &[offset],
            &empty_inputs,
            3,
        )
        .unwrap();
        assert_eq!(raw.result, Stop, "empty offset={offset}");
        assert_eq!(raw.gas.remaining(), 0);
        assert_eq!(interp.memory.len(), 0);
        assert_eq!(raw.gas.memory().words_num, 0);
        assert_eq!(interp.stack.data(), &[U256::ZERO]);
        assert_ferreth_matches_revm(
            &format!("calldataload-empty-{offset}"),
            &[0x35, 0x00],
            &[offset],
            &empty_inputs,
            3,
            None,
        );
    }

    // 2. Nonempty calldata lengths: boundary offsets + full-width offsets.
    for len in [1usize, 31, 32, 33, 65] {
        let data = patterned_calldata(len);
        let inputs = CancunFrameInputs {
            calldata: Bytes::from(data.clone()),
            ..Default::default()
        };
        let offsets = [
            U256::ZERO,
            U256::ONE,
            U256::from(31),
            U256::from(32),
            U256::from(len - 1),
            U256::from(len),
            U256::from(len + 1),
            U256::from(u64::MAX),
            U256::ONE << 64,
            U256::ONE << 128,
            U256::ONE << 192,
            U256::MAX,
        ];
        for offset in offsets {
            let expected = expected_calldataload(&data, offset);
            let (interp, raw) = run_cancun_frame_with_inputs(
                &format!("calldataload-len-{len}"),
                &[0x35, 0x00],
                &[offset],
                &inputs,
                3,
            )
            .unwrap();
            assert_eq!(raw.result, Stop, "len={len} offset={offset}");
            assert_eq!(raw.gas.remaining(), 0);
            assert_eq!(interp.memory.len(), 0);
            assert_eq!(raw.gas.memory().words_num, 0);
            assert_eq!(
                interp.stack.data(),
                &[expected],
                "len={len} offset={offset}"
            );
            assert_ferreth_matches_revm(
                &format!("calldataload-len-{len}-offset-{offset}"),
                &[0x35, 0x00],
                &[offset],
                &inputs,
                3,
                None,
            );
        }
    }

    // 3. Exhaustive short-tail right-zero-padding for 1..=31 remaining bytes.
    let data_32 = patterned_calldata(32);
    let inputs_32 = CancunFrameInputs {
        calldata: Bytes::from(data_32.clone()),
        ..Default::default()
    };
    for offset in 0usize..=33 {
        let expected = expected_calldataload(&data_32, U256::from(offset));
        let (interp, raw) = run_cancun_frame_with_inputs(
            &format!("calldataload-tail-{offset}"),
            &[0x35, 0x00],
            &[U256::from(offset)],
            &inputs_32,
            3,
        )
        .unwrap();
        assert_eq!(raw.result, Stop, "tail offset={offset}");
        assert_eq!(raw.gas.remaining(), 0);
        assert_eq!(interp.memory.len(), 0);
        assert_eq!(interp.stack.data(), &[expected], "tail offset={offset}");
        assert_ferreth_matches_revm(
            &format!("calldataload-tail-{offset}"),
            &[0x35, 0x00],
            &[U256::from(offset)],
            &inputs_32,
            3,
            None,
        );
    }

    // 4. Gas boundaries, underflow precedence, and full-depth 1024 admissibility.
    for (gas, expected_res, expected_raw_rem) in [
        (0u64, OutOfGas, 0u64),
        (2, OutOfGas, 0),
        (3, StackUnderflow, 0),
        (10, StackUnderflow, 7),
    ] {
        let (interp, raw) = run_cancun_frame_with_inputs(
            "calldataload-empty-stack",
            &[0x35, 0x00],
            &[],
            &inputs_32,
            gas,
        )
        .unwrap();
        assert_eq!(raw.result, expected_res, "empty stack gas={gas}");
        assert_eq!(raw.gas.remaining(), expected_raw_rem);
        assert!(interp.stack.is_empty());
        assert_eq!(interp.memory.len(), 0);
        assert_ferreth_matches_revm(
            &format!("calldataload-empty-stack-gas-{gas}"),
            &[0x35, 0x00],
            &[],
            &inputs_32,
            gas,
            Some(&[]),
        );
    }

    for (gas, expected_res, expected_raw_rem) in [
        (2u64, OutOfGas, 0u64),
        (3, Stop, 0),
        (4, Stop, 1),
        (u64::MAX, Stop, u64::MAX - 3),
    ] {
        let (interp, raw) = run_cancun_frame_with_inputs(
            "calldataload-depth1-gas",
            &[0x35, 0x00],
            &[U256::ONE],
            &inputs_32,
            gas,
        )
        .unwrap();
        assert_eq!(raw.result, expected_res, "depth=1 gas={gas}");
        assert_eq!(raw.gas.remaining(), expected_raw_rem);
        if expected_res.is_ok() {
            assert_eq!(
                interp.stack.data(),
                &[expected_calldataload(&data_32, U256::ONE)]
            );
        } else {
            // Raw REVM OOG preserves the offset on stack.
            assert_eq!(interp.stack.data(), &[U256::ONE]);
        }
        assert_eq!(interp.memory.len(), 0);
        assert_ferreth_matches_revm(
            &format!("calldataload-depth1-gas-{gas}"),
            &[0x35, 0x00],
            &[U256::ONE],
            &inputs_32,
            gas,
            Some(&[U256::ONE]),
        );
    }

    // Full stack (depth 1024): CALLDATALOAD replaces top word in-place without overflow.
    let mut stack_1024: Vec<_> = (0..1024).map(U256::from).collect();
    stack_1024[1023] = U256::from(4);
    let (interp, raw) = run_cancun_frame_with_inputs(
        "calldataload-depth-1024",
        &[0x35, 0x00],
        &stack_1024,
        &inputs_32,
        3,
    )
    .unwrap();
    assert_eq!(raw.result, Stop);
    assert_eq!(raw.gas.remaining(), 0);
    assert_eq!(interp.stack.len(), 1024);
    assert_eq!(
        interp.stack.data()[1023],
        expected_calldataload(&data_32, U256::from(4))
    );
    assert_eq!(interp.memory.len(), 0);
    assert_ferreth_matches_revm(
        "calldataload-depth-1024",
        &[0x35, 0x00],
        &stack_1024,
        &inputs_32,
        3,
        None,
    );

    // Depth 1024 with gas 2 -> OOG.
    let (_, raw) = run_cancun_frame_with_inputs(
        "calldataload-depth-1024-oog",
        &[0x35, 0x00],
        &stack_1024,
        &inputs_32,
        2,
    )
    .unwrap();
    assert_eq!(raw.result, OutOfGas);
    assert_eq!(raw.gas.remaining(), 0);
    assert_ferreth_matches_revm(
        "calldataload-depth-1024-oog",
        &[0x35, 0x00],
        &stack_1024,
        &inputs_32,
        2,
        Some(&stack_1024),
    );

    // Successor GAS after PUSH0; CALLDATALOAD; GAS; STOP.
    let (interp, raw) = run_cancun_frame_with_inputs(
        "calldataload-gas-successor",
        &[0x5f, 0x35, 0x5a, 0x00],
        &[],
        &inputs_32,
        10,
    )
    .unwrap();
    assert_eq!(raw.result, Stop);
    assert_eq!(raw.gas.remaining(), 3);
    assert_eq!(
        interp.stack.data(),
        &[expected_calldataload(&data_32, U256::ZERO), U256::from(3)]
    );
    assert_eq!(interp.memory.len(), 0);
    assert_ferreth_matches_revm(
        "calldataload-gas-successor",
        &[0x5f, 0x35, 0x5a, 0x00],
        &[],
        &inputs_32,
        10,
        None,
    );
}

#[test]
fn revm_straight_line_frame_inputs_compose_with_memory_word_and_return() {
    // Full Frame Inputs composition combining CALLER, CALLVALUE, CALLDATALOAD,
    // CALLDATASIZE, SHR, EQ, ADD, MSTORE, MLOAD, GAS, and RETURN.
    let mut calldata = Vec::with_capacity(36);
    calldata.extend_from_slice(&[0x70, 0xa0, 0x82, 0x31]);
    calldata.extend_from_slice(&[0u8; 12]);
    calldata.extend_from_slice(&CALLER_FULL);

    let inputs = CancunFrameInputs {
        caller: Address::from(CALLER_FULL),
        origin: Address::from(DISTINCT_ORIGIN),
        call_value: U256::from(7),
        calldata: Bytes::from(calldata),
    };

    let code = hex::decode("5f3560e01c6004353314340136015f525f51015f525a60205ff3").unwrap();
    let expected_sum = U256::from(0x70a0_8231_u64 + 44);
    let expected_output = expected_sum.to_be_bytes::<32>();

    let (interp, raw) =
        run_cancun_frame_with_inputs("compose-exact", &code, &[], &inputs, 60).unwrap();
    assert_eq!(raw.result, Return);
    assert_eq!(raw.gas.remaining(), 0);
    assert_eq!(interp.memory.len(), 32);
    assert_eq!(raw.gas.memory().words_num, 1);
    assert_eq!(raw.output.as_ref(), expected_output.as_slice());
    assert_eq!(interp.stack.data(), &[U256::from(5)]);
    assert_eq!(interp.bytecode.pc(), code.len());
    assert_ferreth_matches_revm("compose-exact", &code, &[], &inputs, 60, None);

    // One gas short fails on the final PUSH0 before RETURN, leaving mem[0..32] = sum.
    let (interp, raw) =
        run_cancun_frame_with_inputs("compose-short", &code, &[], &inputs, 59).unwrap();
    assert_eq!(raw.result, OutOfGas);
    assert_eq!(raw.gas.remaining(), 0);
    assert_eq!(interp.memory.len(), 32);
    assert_eq!(
        interp.memory.slice_len(0, 32).as_ref(),
        expected_output.as_slice()
    );
    assert!(raw.output.is_empty());
    assert_ferreth_matches_revm(
        "compose-short",
        &code,
        &[],
        &inputs,
        59,
        Some(&[U256::from(4), U256::from(32)]),
    );

    // Reuse one compiled verified image across distinct calldata lengths,
    // callers, values, and admissible memory windows against direct REVM.
    let compiled = compile_evm_bytecode(&code).unwrap();
    for (id, caller, call_value, data, window) in [
        ("reuse-empty", Address::ZERO, U256::ZERO, Vec::new(), None),
        (
            "reuse-1b",
            Address::from(CALLER_LEADING_ZERO),
            U256::ONE,
            vec![0xfe],
            Some(32u64),
        ),
        (
            "reuse-31b",
            Address::from(CALLER_FULL),
            U256::from(123),
            patterned_calldata(31),
            Some(64),
        ),
        (
            "reuse-33b",
            Address::from(CALLER_FULL),
            U256::from_be_bytes(ASCENDING_WORD),
            patterned_calldata(33),
            Some(UNASSIGNED_REGION.size() - 64),
        ),
        (
            "reuse-68b",
            Address::repeat_byte(0x99),
            U256::MAX,
            patterned_calldata(68),
            None,
        ),
    ] {
        let case_inputs = CancunFrameInputs {
            caller,
            origin: Address::from(DISTINCT_ORIGIN),
            call_value,
            calldata: Bytes::from(data),
        };
        let (revm_interp, revm_raw) =
            run_cancun_frame_with_inputs(id, &code, &[], &case_inputs, 60).unwrap();
        let finputs = ferreth_inputs(&case_inputs);
        let ferreth = match window {
            Some(w) => execute_compiled_program_with_memory_window(&compiled, &[], &finputs, w, 60)
                .unwrap(),
            None => {
                execute_compiled_program_with_frame_inputs(&compiled, &[], &finputs, 60).unwrap()
            }
        };
        assert_eq!(ferreth.machine_code(), compiled.machine_code(), "{id}");
        let guest = ferreth.guest_result();
        assert_eq!(guest.status(), GuestExecutionStatus::Normal, "{id}");
        assert_eq!(
            guest.success_reason(),
            Some(GuestSuccessReason::Return),
            "{id}"
        );
        assert_eq!(guest.remaining_gas(), revm_raw.gas.remaining(), "{id}");
        assert_eq!(guest.return_data(), revm_raw.output.as_ref(), "{id}");
        assert_eq!(guest.stack(), revm_interp.stack.data().as_slice(), "{id}");
    }
}
