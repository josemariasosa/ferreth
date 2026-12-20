use super::{decode, decode_detailed, DecodeError, DecodedInstruction, Instruction};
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
fn decodes_indexed_dup_with_exact_offsets_and_terminal_cutoffs() {
    for index in 2..=16u8 {
        let opcode = 0x7f + index;
        assert_eq!(decode(&[opcode]), Ok(vec![Instruction::Dup(index)]));
        assert_eq!(
            decode_detailed(&[0x60, opcode, opcode, 0xf3, 0x90]),
            Ok(vec![
                DecodedInstruction::Push {
                    value: U256::from(opcode),
                    opcode: 0x60,
                    offset: 0
                },
                DecodedInstruction::Dup { index, offset: 2 },
                DecodedInstruction::Return { offset: 3 },
            ])
        );
        assert_eq!(decode(&[0, opcode]), Ok(vec![Instruction::Stop]));
    }
    assert_eq!(
        decode(&[0xa0]),
        Err(DecodeError::UnsupportedOpcode {
            offset: 0,
            opcode: 0xa0
        })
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
fn mstore_admission_preserves_push_boundaries_and_first_stop() {
    let code = [0x60, 0x52, 0x52, 0x00, 0xf3];
    assert_eq!(
        decode_detailed(&code),
        Ok(vec![
            DecodedInstruction::Push {
                value: U256::from(0x52),
                opcode: 0x60,
                offset: 0
            },
            DecodedInstruction::Mstore { offset: 2 },
            DecodedInstruction::Stop { offset: 3 },
        ]),
    );
    assert_eq!(decode(&[0x52]), Ok(vec![Instruction::Mstore]));
    assert_eq!(
        decode_detailed(&[0x51]),
        Ok(vec![DecodedInstruction::Mload { offset: 0 }])
    );
    assert_eq!(decode(&[0x51]), Ok(vec![Instruction::Mload]));
    for opcode in [0x53, 0x59, 0xfd] {
        assert_eq!(
            decode_detailed(&[0x52, opcode]),
            Err(DecodeError::UnsupportedOpcode { offset: 1, opcode }),
        );
    }
}

#[test]
fn decodes_indexed_swap_with_exact_offsets_and_terminal_cutoffs() {
    for index in 1..=16u8 {
        let opcode = 0x8f + index;
        assert_eq!(decode(&[opcode]), Ok(vec![Instruction::Swap(index)]));
        let mut bytes = vec![0x7f];
        bytes.extend([opcode; 32]);
        bytes.extend([opcode, 0xf3, 0xa0]);
        assert_eq!(
            decode_detailed(&bytes),
            Ok(vec![
                DecodedInstruction::Push {
                    value: U256::from_be_bytes([opcode; 32]),
                    opcode: 0x7f,
                    offset: 0
                },
                DecodedInstruction::Swap { index, offset: 33 },
                DecodedInstruction::Return { offset: 34 },
            ])
        );
        assert_eq!(decode(&[0, opcode]), Ok(vec![Instruction::Stop]));
    }
}

#[test]
fn decodes_comparison_bitwise_with_exact_offsets() {
    use super::WordOp;
    for (opcode, op) in [
        (0x10, WordOp::Lt),
        (0x11, WordOp::Gt),
        (0x12, WordOp::Slt),
        (0x14, WordOp::Eq),
        (0x15, WordOp::Iszero),
        (0x16, WordOp::And),
        (0x17, WordOp::Or),
        (0x19, WordOp::Not),
        (0x1b, WordOp::Shl),
        (0x1c, WordOp::Shr),
    ] {
        assert_eq!(decode(&[opcode]), Ok(vec![Instruction::Word(op)]));
        let mut code = vec![0x7f];
        code.extend([opcode; 32]);
        code.extend([opcode, 0xf3, 0x1b]);
        assert_eq!(
            decode_detailed(&code).unwrap(),
            [
                DecodedInstruction::Push {
                    value: U256::from_be_bytes([opcode; 32]),
                    opcode: 0x7f,
                    offset: 0
                },
                DecodedInstruction::Word { op, offset: 33 },
                DecodedInstruction::Return { offset: 34 },
            ]
        );
        assert_eq!(decode(&[0, opcode]), Ok(vec![Instruction::Stop]));
    }
    for opcode in [0x13, 0x18, 0x1a, 0x1d] {
        assert_eq!(
            decode(&[0x60, opcode, opcode]),
            Err(DecodeError::UnsupportedOpcode { offset: 2, opcode })
        );
    }
}

#[test]
fn decodes_frame_input_opcodes_while_rejecting_calldatacopy() {
    assert_eq!(
        decode(&[0x33, 0x34, 0x35, 0x36, 0x00]),
        Ok(vec![
            Instruction::Caller,
            Instruction::CallValue,
            Instruction::CallDataLoad,
            Instruction::CallDataSize,
            Instruction::Stop,
        ])
    );
    assert_eq!(
        decode_detailed(&[0x60, 0x33, 0x33, 0x34, 0x35, 0x36, 0xf3, 0x37]),
        Ok(vec![
            DecodedInstruction::Push {
                value: U256::from(0x33),
                opcode: 0x60,
                offset: 0,
            },
            DecodedInstruction::Caller { offset: 2 },
            DecodedInstruction::CallValue { offset: 3 },
            DecodedInstruction::CallDataLoad { offset: 4 },
            DecodedInstruction::CallDataSize { offset: 5 },
            DecodedInstruction::Return { offset: 6 },
        ])
    );
    assert_eq!(
        decode_detailed(&[0x33, 0x37]),
        Err(DecodeError::UnsupportedOpcode {
            offset: 1,
            opcode: 0x37
        })
    );
}
