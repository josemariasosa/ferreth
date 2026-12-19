//! Operation selection for standalone RV64 arithmetic.
//!
//! Canonical RV64 lowering takes [`crate::DecodedInstruction`] directly.

use crate::rv64;

pub(crate) mod runner;

/// Selects a standalone RV64 ADD or SUB routine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Opcode {
    Add,
    Sub,
}

impl Opcode {
    pub fn from_byte(byte: u8) -> Option<Self> {
        match byte {
            0x01 => Some(Self::Add),
            0x03 => Some(Self::Sub),
            _ => None,
        }
    }

    pub fn assembly(&self) -> String {
        match self {
            Self::Add => rv64::opcodes::add::generate_add(),
            Self::Sub => rv64::opcodes::sub::generate_sub(),
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Add => "ADD",
            Self::Sub => "SUB",
        }
    }

    pub const fn evm_byte(self) -> u8 {
        match self {
            Self::Add => 0x01,
            Self::Sub => 0x03,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Opcode;

    #[test]
    fn identifies_add_opcode() {
        assert_eq!(Opcode::from_byte(0x01), Some(Opcode::Add));
        assert_eq!(Opcode::from_byte(0x03), Some(Opcode::Sub));
        assert_eq!(Opcode::from_byte(0x00), None);
    }
}
