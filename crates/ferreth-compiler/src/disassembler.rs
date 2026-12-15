//! Static EVM bytecode disassembly.
//!
//! This walks the whole byte stream (including bytes after `STOP`) using the
//! same PUSH width rule as [`crate::decode_detailed`]. It does not execute,
//! simulate a stack, or imply that the RV64 compiler supports an opcode.

use std::fmt::Write;

use crate::{
    evm::opcodes::{mnemonic, push_width},
    hex::hex,
};

pub use crate::hex::parse_hex;

/// Classification of one disassembled byte span.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DisassembledKind {
    /// A defined Cancun opcode. `immediate` is `Some` for complete PUSH1-PUSH32.
    Known {
        mnemonic: String,
        immediate: Option<Vec<u8>>,
    },
    /// A PUSH whose immediate runs past the end of the bytecode. `immediate`
    /// holds only the available bytes; `missing` counts the absent ones.
    TruncatedPush {
        mnemonic: String,
        immediate: Vec<u8>,
        missing: usize,
    },
    /// A byte that is not a defined opcode in Cancun.
    Undefined,
}

/// One instruction span: `bytes` is exactly `bytecode[pc..pc + bytes.len()]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DisassembledInstruction {
    pub pc: usize,
    pub bytes: Vec<u8>,
    pub kind: DisassembledKind,
}

impl DisassembledInstruction {
    /// Human-readable opcode column text.
    pub fn text(&self) -> String {
        match &self.kind {
            DisassembledKind::Known {
                mnemonic,
                immediate: None,
            } => mnemonic.clone(),
            DisassembledKind::Known {
                mnemonic,
                immediate: Some(value),
            } => format!("{mnemonic} 0x{}", hex(value)),
            DisassembledKind::TruncatedPush {
                mnemonic,
                immediate,
                missing,
            } => {
                let plural = if *missing == 1 { "" } else { "s" };
                let shown = if immediate.is_empty() {
                    String::new()
                } else {
                    format!(" 0x{}", hex(immediate))
                };
                format!("{mnemonic}{shown} (truncated: missing {missing} immediate byte{plural})")
            }
            DisassembledKind::Undefined => format!("UNKNOWN (0x{:02x})", self.bytes[0]),
        }
    }
}

/// Disassembles every byte of `bytecode`; no byte is skipped or covered twice.
pub fn disassemble(bytecode: &[u8]) -> Vec<DisassembledInstruction> {
    let mut instructions = Vec::new();
    let mut pc = 0;
    while pc < bytecode.len() {
        let opcode = bytecode[pc];
        let start = pc;
        pc += 1;
        let kind = match (mnemonic(opcode), push_width(opcode)) {
            (None, _) => DisassembledKind::Undefined,
            (Some(mnemonic), None | Some(0)) => DisassembledKind::Known {
                mnemonic,
                immediate: None,
            },
            (Some(mnemonic), Some(width)) => {
                let available = (bytecode.len() - pc).min(width);
                let immediate = bytecode[pc..pc + available].to_vec();
                pc += available;
                if available < width {
                    DisassembledKind::TruncatedPush {
                        mnemonic,
                        immediate,
                        missing: width - available,
                    }
                } else {
                    DisassembledKind::Known {
                        mnemonic,
                        immediate: Some(immediate),
                    }
                }
            }
        };
        instructions.push(DisassembledInstruction {
            pc: start,
            bytes: bytecode[start..pc].to_vec(),
            kind,
        });
    }
    instructions
}

/// Renders an aligned `PC  BYTES  OPCODE` table.
pub fn format_disassembly(instructions: &[DisassembledInstruction]) -> String {
    let rows: Vec<_> = instructions
        .iter()
        .map(|instruction| (instruction.pc, hex(&instruction.bytes), instruction.text()))
        .collect();
    let pc_width = rows
        .last()
        .map_or(4, |(pc, _, _)| format!("{pc:04x}").len())
        + 2;
    let bytes_width = rows
        .iter()
        .map(|(_, bytes, _)| bytes.len())
        .chain([10])
        .max()
        .unwrap_or(5);
    let mut out = String::new();
    let _ = writeln!(
        out,
        "{:<pc_width$}  {:<bytes_width$}  OPCODE",
        "PC", "BYTES"
    );
    for (pc, bytes, text) in rows {
        let _ = writeln!(
            out,
            "{:<pc_width$}  {bytes:<bytes_width$}  {text}",
            format!("0x{pc:04x}")
        );
    }
    out
}

#[cfg(test)]
mod tests;
