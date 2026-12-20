//! EVM bytecode decoding for the compiler frontend.
//!
//! Produces instructions and source offsets independently of RV64 lowering and execution.

use alloy_primitives::U256;

use super::opcodes::push_width;

/// Fixed-cost full-width comparison and bitwise operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum WordOp {
    Lt = 0x10,
    Gt = 0x11,
    Slt = 0x12,
    Eq = 0x14,
    Iszero = 0x15,
    And = 0x16,
    Or = 0x17,
    Not = 0x19,
    Shl = 0x1b,
    Shr = 0x1c,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Instruction {
    Stop,
    Push(U256),
    Add,
    Sub,
    Word(WordOp),
    Pop,
    Dup1,
    Dup(u8),
    Swap(u8),
    Gas,
    Mload,
    Mstore,
    Return,
    Caller,
    CallValue,
    CallDataLoad,
    CallDataSize,
}

/// One decoded EVM instruction with source metadata for compiler diagnostics.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodedInstruction {
    Stop {
        offset: usize,
    },
    Push {
        value: U256,
        opcode: u8,
        offset: usize,
    },
    Add {
        offset: usize,
    },
    Sub {
        offset: usize,
    },
    Word {
        op: WordOp,
        offset: usize,
    },
    Pop {
        offset: usize,
    },
    Dup1 {
        offset: usize,
    },
    Dup {
        index: u8,
        offset: usize,
    },
    Swap {
        index: u8,
        offset: usize,
    },
    Return {
        offset: usize,
    },
    Mstore {
        offset: usize,
    },
    Mload {
        offset: usize,
    },
    Gas {
        offset: usize,
    },
    Caller {
        offset: usize,
    },
    CallValue {
        offset: usize,
    },
    CallDataLoad {
        offset: usize,
    },
    CallDataSize {
        offset: usize,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeError {
    UnsupportedOpcode {
        offset: usize,
        opcode: u8,
    },
    /// Retained for source compatibility. The decoder now zero-pads missing
    /// PUSH immediate bytes and no longer emits this error.
    TruncatedPush {
        offset: usize,
        opcode: u8,
        expected: usize,
        available: usize,
    },
}

impl std::fmt::Display for DecodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnsupportedOpcode { offset, opcode } => {
                write!(f, "unsupported opcode 0x{opcode:02x} at byte offset {offset}")
            }
            Self::TruncatedPush {
                offset,
                opcode,
                expected,
                available,
            } => write!(
                f,
                "truncated PUSH opcode 0x{opcode:02x} at byte offset {offset}: expected {expected} immediate bytes, found {available}"
            ),
        }
    }
}

impl std::error::Error for DecodeError {}

/// Projects the execution decoder's Cancun subset into [`Instruction`] values.
/// Use [`decode_detailed`] to retain opcodes and byte offsets.
///
/// Decoding ends at the first `STOP` or `RETURN`, so bytes after it are unreachable and
/// intentionally not interpreted as EVM instructions.
pub fn decode(bytecode: &[u8]) -> Result<Vec<Instruction>, DecodeError> {
    decode_detailed(bytecode).map(|instructions| {
        instructions
            .into_iter()
            .map(|instruction| match instruction {
                DecodedInstruction::Stop { .. } => Instruction::Stop,
                DecodedInstruction::Push { value, .. } => Instruction::Push(value),
                DecodedInstruction::Add { .. } => Instruction::Add,
                DecodedInstruction::Sub { .. } => Instruction::Sub,
                DecodedInstruction::Word { op, .. } => Instruction::Word(op),
                DecodedInstruction::Pop { .. } => Instruction::Pop,
                DecodedInstruction::Dup1 { .. } => Instruction::Dup1,
                DecodedInstruction::Dup { index, .. } => Instruction::Dup(index),
                DecodedInstruction::Swap { index, .. } => Instruction::Swap(index),
                DecodedInstruction::Return { .. } => Instruction::Return,
                DecodedInstruction::Mstore { .. } => Instruction::Mstore,
                DecodedInstruction::Mload { .. } => Instruction::Mload,
                DecodedInstruction::Gas { .. } => Instruction::Gas,
                DecodedInstruction::Caller { .. } => Instruction::Caller,
                DecodedInstruction::CallValue { .. } => Instruction::CallValue,
                DecodedInstruction::CallDataLoad { .. } => Instruction::CallDataLoad,
                DecodedInstruction::CallDataSize { .. } => Instruction::CallDataSize,
            })
            .collect()
    })
}

/// Decodes bytecode once while retaining opcode and byte-offset metadata.
/// A PUSH that extends past the end of bytecode fills its missing trailing
/// immediate bytes with zeros.
pub fn decode_detailed(bytecode: &[u8]) -> Result<Vec<DecodedInstruction>, DecodeError> {
    let mut instructions = Vec::new();
    let mut pc = 0;
    while pc < bytecode.len() {
        let offset = pc;
        let opcode = bytecode[pc];
        pc += 1;
        let instruction = match opcode {
            0x00 => DecodedInstruction::Stop { offset },
            0x01 => DecodedInstruction::Add { offset },
            0x03 => DecodedInstruction::Sub { offset },
            0x10 => DecodedInstruction::Word {
                op: WordOp::Lt,
                offset,
            },
            0x11 => DecodedInstruction::Word {
                op: WordOp::Gt,
                offset,
            },
            0x12 => DecodedInstruction::Word {
                op: WordOp::Slt,
                offset,
            },
            0x14 => DecodedInstruction::Word {
                op: WordOp::Eq,
                offset,
            },
            0x15 => DecodedInstruction::Word {
                op: WordOp::Iszero,
                offset,
            },
            0x16 => DecodedInstruction::Word {
                op: WordOp::And,
                offset,
            },
            0x17 => DecodedInstruction::Word {
                op: WordOp::Or,
                offset,
            },
            0x19 => DecodedInstruction::Word {
                op: WordOp::Not,
                offset,
            },
            0x1b => DecodedInstruction::Word {
                op: WordOp::Shl,
                offset,
            },
            0x1c => DecodedInstruction::Word {
                op: WordOp::Shr,
                offset,
            },
            0x33 => DecodedInstruction::Caller { offset },
            0x34 => DecodedInstruction::CallValue { offset },
            0x35 => DecodedInstruction::CallDataLoad { offset },
            0x36 => DecodedInstruction::CallDataSize { offset },
            0x50 => DecodedInstruction::Pop { offset },
            0xf3 => DecodedInstruction::Return { offset },
            0x51 => DecodedInstruction::Mload { offset },
            0x52 => DecodedInstruction::Mstore { offset },
            0x5a => DecodedInstruction::Gas { offset },
            0x80 => DecodedInstruction::Dup1 { offset },
            0x81..=0x8f => DecodedInstruction::Dup {
                index: opcode - 0x7f,
                offset,
            },
            0x90..=0x9f => DecodedInstruction::Swap {
                index: opcode - 0x8f,
                offset,
            },
            0x5f..=0x7f => {
                let width = push_width(opcode).expect("0x5f..=0x7f are PUSH opcodes");
                let available = width.min(bytecode.len() - pc);
                let mut bytes = [0; 32];
                let immediate_start = bytes.len() - width;
                bytes[immediate_start..immediate_start + available]
                    .copy_from_slice(&bytecode[pc..pc + available]);
                pc += width;
                DecodedInstruction::Push {
                    value: U256::from_be_bytes(bytes),
                    opcode,
                    offset,
                }
            }
            _ => return Err(DecodeError::UnsupportedOpcode { offset, opcode }),
        };
        let is_terminal = matches!(
            instruction,
            DecodedInstruction::Stop { .. } | DecodedInstruction::Return { .. }
        );
        instructions.push(instruction);
        if is_terminal {
            break;
        }
    }
    Ok(instructions)
}

#[cfg(test)]
mod tests;
