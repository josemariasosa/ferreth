//! EVM bytecode decoding for the compiler frontend.
//!
//! Produces instructions and source offsets independently of RV64 lowering and execution.

use alloy_primitives::U256;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Instruction {
    Stop,
    Push(U256),
    Add,
    Sub,
    Pop,
    Dup1,
    Gas,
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
    Pop {
        offset: usize,
    },
    Dup1 {
        offset: usize,
    },
    Gas {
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
/// Decoding ends at the first `STOP`, so bytes after it are unreachable and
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
                DecodedInstruction::Pop { .. } => Instruction::Pop,
                DecodedInstruction::Dup1 { .. } => Instruction::Dup1,
                DecodedInstruction::Gas { .. } => Instruction::Gas,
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
            0x50 => DecodedInstruction::Pop { offset },
            0x5a => DecodedInstruction::Gas { offset },
            0x80 => DecodedInstruction::Dup1 { offset },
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
        let is_stop = matches!(instruction, DecodedInstruction::Stop { .. });
        instructions.push(instruction);
        if is_stop {
            break;
        }
    }
    Ok(instructions)
}

/// Immediate byte count for `PUSH0` (0x5f) through `PUSH32` (0x7f).
pub(crate) const fn push_width(opcode: u8) -> Option<usize> {
    match opcode {
        0x5f..=0x7f => Some((opcode - 0x5f) as usize),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
