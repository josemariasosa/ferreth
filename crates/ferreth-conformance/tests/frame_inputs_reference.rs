//! Direct Cancun REVM reference vectors and baseline Ferreth RED probes for
//! the four immutable Frame Input opcodes:
//! CALLER (0x33), CALLVALUE (0x34), CALLDATALOAD (0x35), CALLDATASIZE (0x36).
//!
//! These tests pin raw direct-frame REVM 43.0.3 / interpreter 43.0.2 behavior
//! and record the pre-implementation Ferreth admission baseline without
//! modifying production compiler code.

use ferreth_compiler::{
    DecodeError,
    compiler::{CompileError, compile_evm_bytecode},
    decode_detailed,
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

#[test]
fn ferreth_baseline_rejects_frame_input_opcodes_at_decode() {
    // RED probes confirming the untouched compiler rejects 0x33..=0x36 at exact offsets.
    let cases: &[(&str, &[u8], usize, u8)] = &[
        ("caller-at-0", &[0x33, 0x00], 0, 0x33),
        ("callvalue-at-0", &[0x34, 0x00], 0, 0x34),
        ("calldataload-at-0", &[0x35, 0x00], 0, 0x35),
        ("calldatasize-at-0", &[0x36, 0x00], 0, 0x36),
        ("caller-after-push1", &[0x60, 0x00, 0x33, 0x00], 2, 0x33),
        ("calldataload-after-push0", &[0x5f, 0x35, 0x00], 1, 0x35),
        (
            "calldatasize-after-push32",
            &[&[0x7f][..], &ASCENDING_WORD[..], &[0x36, 0x00][..]].concat(),
            33,
            0x36,
        ),
    ];

    for &(id, bytecode, expected_offset, expected_opcode) in cases {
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

    // STOP and RETURN continue to cut decoding before trailing unimplemented bytes.
    assert!(compile_evm_bytecode(&[0x00, 0x33, 0x34, 0x35, 0x36]).is_ok());
    assert!(compile_evm_bytecode(&[0x5f, 0x5f, 0xf3, 0x33, 0x34, 0x35, 0x36]).is_ok());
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

        // CALLER alone followed by GAS and STOP.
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
    }

    // 2. Exact gas boundaries (0, 1, 2, 3, u64::MAX).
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
        assert_eq!(
            settled_remaining(raw.result, raw.gas.remaining()),
            if expected_res.is_ok() {
                expected_raw_rem
            } else {
                0
            }
        );
        assert_eq!(interp.stack.data(), expected_stack.as_slice());
        assert_eq!(interp.memory.len(), 0);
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
    }

    let stack_1023: Vec<_> = (0..1023).map(U256::from).collect();
    let (interp, raw) =
        run_cancun_frame_with_inputs("callvalue-1023", &[0x34, 0x00], &stack_1023, &inputs, 2)
            .unwrap();
    assert_eq!(raw.result, Stop);
    assert_eq!(interp.stack.len(), 1024);
    assert_eq!(interp.stack.data()[1023], ascending);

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
    }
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
    }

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
}

#[test]
fn revm_straight_line_frame_inputs_compose_with_memory_word_and_return() {
    // Calldata mimics balanceOf(CALLER_FULL): 4-byte selector 0x70a08231 + 32-byte padded address.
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

    // Straight-line program (no jumps):
    //   5f          PUSH0             (2)  -> [0]
    //   35          CALLDATALOAD      (3)  -> [selector << 224 | ...]
    //   60 e0       PUSH1 0xe0        (3)  -> [word, 224]
    //   1c          SHR               (3)  -> [0x70a08231]
    //   60 04       PUSH1 4           (3)  -> [sel, 4]
    //   35          CALLDATALOAD      (3)  -> [sel, caller_arg]
    //   33          CALLER            (2)  -> [sel, caller_arg, caller]
    //   14          EQ                (3)  -> [sel, 1]
    //   34          CALLVALUE         (2)  -> [sel, 1, 7]
    //   01          ADD               (3)  -> [sel, 8]
    //   36          CALLDATASIZE      (2)  -> [sel, 8, 36]
    //   01          ADD               (3)  -> [sel, 44]
    //   5f          PUSH0             (2)  -> [sel, 44, 0]
    //   52          MSTORE            (3+3)-> [sel], mem[0..32] = 44
    //   5f          PUSH0             (2)  -> [sel, 0]
    //   51          MLOAD             (3)  -> [sel, 44]
    //   01          ADD               (3)  -> [0x70a08231 + 44]
    //   5f          PUSH0             (2)  -> [sum, 0]
    //   52          MSTORE            (3)  -> [], mem[0..32] = sum
    //   5a          GAS               (2)  -> [rem]
    //   60 20       PUSH1 32          (3)  -> [rem, 32]
    //   5f          PUSH0             (2)  -> [rem, 32, 0]
    //   f3          RETURN            (0)  -> output = mem[0..32], stack = [rem]
    // Total exact gas: 2+3+3+3+3+3+2+3+2+3+2+3+2+6+2+3+3+2+3+2+3+2+0 = 60.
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
}
