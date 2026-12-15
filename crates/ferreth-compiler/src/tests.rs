use super::{
    add_u256, decode, decode_detailed, sub_u256, DecodeError, DecodedInstruction, Instruction,
    Opcode,
};
use alloy_primitives::U256;

#[test]
fn decodes_push_widths_and_opcode_like_immediates() {
    assert_eq!(decode(&[]), Ok(vec![]));
    assert_eq!(
        decode(&[0x60, 0x03, 0x01]),
        Ok(vec![Instruction::Push(U256::from(3)), Instruction::Add])
    );
    for width in 0..=32 {
        let immediate: Vec<u8> = (0..width)
            .map(|index| [0x01, 0x03, 0x60, 0x7f, 0x02][index % 5])
            .collect();
        let mut bytecode = vec![0x5f + width as u8];
        bytecode.extend_from_slice(&immediate);
        bytecode.push(0x03);
        let mut bytes = [0; 32];
        bytes[32 - width..].copy_from_slice(&immediate);
        assert_eq!(
            decode(&bytecode),
            Ok(vec![
                Instruction::Push(U256::from_be_bytes(bytes)),
                Instruction::Sub
            ]),
            "PUSH{width}"
        );
    }
}

#[test]
fn decodes_stop_and_ignores_unreachable_trailing_bytes() {
    assert_eq!(decode(&[0x00]), Ok(vec![Instruction::Stop]));
    assert_eq!(
        decode(&[0x60, 0x05, 0x00, 0x02]),
        Ok(vec![Instruction::Push(U256::from(5)), Instruction::Stop])
    );
}

#[test]
fn decodes_dup1_and_ignores_it_after_stop() {
    assert_eq!(decode(&[0x80]), Ok(vec![Instruction::Dup1]));
    assert_eq!(
        decode(&[0x60, 0x05, 0x00, 0x80]),
        Ok(vec![Instruction::Push(U256::from(5)), Instruction::Stop])
    );
}

#[test]
fn rejects_unsupported_opcodes_at_byte_offsets() {
    let unsupported = decode(&[0x61, 0x02, 0x01, 0x02]).unwrap_err();
    assert_eq!(
        unsupported,
        DecodeError::UnsupportedOpcode {
            offset: 3,
            opcode: 0x02
        }
    );
    assert_eq!(
        unsupported.to_string(),
        "unsupported opcode 0x02 at byte offset 3"
    );
}

#[test]
fn decodes_truncated_push_immediates_with_trailing_zeros() {
    for (bytecode, value) in [
        (&[0x60][..], 0x00u16),
        (&[0x61, 0xab][..], 0xab00),
        (&[0x61][..], 0x0000),
        (&[0x61, 0xab, 0xcd][..], 0xabcd),
    ] {
        assert_eq!(
            decode_detailed(bytecode),
            Ok(vec![DecodedInstruction::Push {
                value: U256::from(value),
                opcode: bytecode[0],
                offset: 0,
            }]),
            "bytecode={bytecode:02x?}"
        );
    }

    let mut wide_value = [0; 32];
    wide_value[..2].copy_from_slice(&[0x01, 0x03]);
    assert_eq!(
        decode_detailed(&[0x60, 0x7f, 0x7f, 0x01, 0x03]),
        Ok(vec![
            DecodedInstruction::Push {
                value: U256::from(0x7fu8),
                opcode: 0x60,
                offset: 0,
            },
            DecodedInstruction::Push {
                value: U256::from_be_bytes(wide_value),
                opcode: 0x7f,
                offset: 2,
            },
        ])
    );
}

#[test]
fn identifies_add_opcode() {
    assert_eq!(Opcode::from_byte(0x01), Some(Opcode::Add));
    assert_eq!(Opcode::from_byte(0x03), Some(Opcode::Sub));
    assert_eq!(Opcode::from_byte(0x00), None);
}

#[test]
fn zero_operands() {
    assert_eq!(add_u256([0; 4], [0; 4]), [0; 4]);
}

#[test]
fn simple_addition() {
    assert_eq!(add_u256([5, 0, 0, 0], [7, 0, 0, 0]), [12, 0, 0, 0]);
}

#[test]
fn carry_across_limb_boundary() {
    assert_eq!(add_u256([u64::MAX, 0, 0, 0], [1, 0, 0, 0]), [0, 1, 0, 0]);
}

#[test]
fn carry_propagates_through_all_limbs() {
    assert_eq!(
        add_u256([u64::MAX, u64::MAX, u64::MAX, 0], [1, 0, 0, 0]),
        [0, 0, 0, 1]
    );
}

#[test]
fn overflow_wraps_to_zero() {
    assert_eq!(add_u256([u64::MAX; 4], [1, 0, 0, 0]), [0; 4]);
}

#[test]
fn randomized_against_u128_limb_arithmetic() {
    let mut state = 0x1234_5678_9abc_def0_u64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    for _ in 0..10_000 {
        let a = std::array::from_fn(|_| next());
        let b = std::array::from_fn(|_| next());
        let mut expected = [0; 4];
        let mut carry = 0_u128;
        for i in 0..4 {
            let sum = u128::from(a[i]) + u128::from(b[i]) + carry;
            expected[i] = sum as u64;
            carry = sum >> 64;
        }
        assert_eq!(add_u256(a, b), expected, "a={a:?}, b={b:?}");
    }
}

#[test]
fn subtraction_borrows_across_limb_boundary() {
    assert_eq!(sub_u256([0, 1, 0, 0], [1, 0, 0, 0]), [u64::MAX, 0, 0, 0]);
}

#[test]
fn subtraction_borrows_through_all_limbs() {
    assert_eq!(
        sub_u256([0, 0, 0, 1], [1, 0, 0, 0]),
        [u64::MAX, u64::MAX, u64::MAX, 0]
    );
}

#[test]
fn subtraction_wraps_modulo_u256() {
    assert_eq!(sub_u256([0; 4], [1, 0, 0, 0]), [u64::MAX; 4]);
}

#[test]
fn randomized_subtraction_against_u128_limb_arithmetic() {
    let mut state = 0x0fed_cba9_8765_4321_u64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    for _ in 0..10_000 {
        let a = std::array::from_fn(|_| next());
        let b = std::array::from_fn(|_| next());
        let mut expected = [0; 4];
        let mut borrow = 0_u128;
        for i in 0..4 {
            let minuend = u128::from(a[i]);
            let subtrahend = u128::from(b[i]) + borrow;
            expected[i] = minuend.wrapping_sub(subtrahend) as u64;
            borrow = u128::from(minuend < subtrahend);
        }
        assert_eq!(sub_u256(a, b), expected, "a={a:?}, b={b:?}");
    }
}
