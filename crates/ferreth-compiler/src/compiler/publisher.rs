use std::fmt::Write;

use crate::rv64::guest::{
    GuestExecutionStatus, OUT_OF_GAS_EXCEPTION_CODE, PROVISIONAL_STACK_OVERFLOW_EXCEPTION_CODE,
    PROVISIONAL_STACK_UNDERFLOW_EXCEPTION_CODE,
};

/// Emitter-side publisher roles in canonical image order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum PublisherRole {
    Normal,
    Underflow,
    Overflow,
    OutOfGas,
    Resource,
    Return,
}

impl PublisherRole {
    pub(crate) const fn label(self) -> &'static str {
        match self {
            Self::Normal => "normal_exit",
            Self::Overflow => "push1_stack_overflow_exit",
            Self::Underflow => "binary_stack_underflow_exit",
            Self::OutOfGas => "out_of_gas_exit",
            Self::Return => "return_exit",
            Self::Resource => "memory_capacity_exit",
        }
    }

    pub(super) fn assembly(self) -> String {
        let label = self.label();
        if matches!(self, Self::Resource) {
            // a1 carries the checked, rounded memory request.
            return format!(
                "{label}:
    addi t1, s0, -2048
    addi t1, t1, -2048
    addi t0, zero, 1
    slli t0, t0, 63
    or t0, t0, a1
    sd t0, 48(t1)
    jalr zero, -4(t1)
"
            );
        }
        let mut source = format!(
            "{label}:\n\
             \x20   addi t1, s0, -2048\n\
             \x20   addi t1, t1, -2048\n\
             \x20   sd s1, 16(t1)\n"
        );
        let code = match self {
            Self::Normal | Self::Return => None,
            Self::Resource => unreachable!(),
            Self::Overflow => Some(PROVISIONAL_STACK_OVERFLOW_EXCEPTION_CODE),
            Self::Underflow => Some(PROVISIONAL_STACK_UNDERFLOW_EXCEPTION_CODE),
            Self::OutOfGas => Some(OUT_OF_GAS_EXCEPTION_CODE),
        };
        let status = if let Some(code) = code {
            writeln!(source, "    addi t0, zero, {code}\n    sd t0, 8(t1)").unwrap();
            source.push_str("    sd zero, 32(t1)\n    sd zero, 40(t1)\n");
            GuestExecutionStatus::GuestException
        } else {
            // Fresh metadata supplies the zero exception code on either success route.
            source.push_str("    ld t0, 32(t1)\n    sd t0, 40(t1)\n");
            if matches!(self, Self::Return) {
                source.push_str("    sd a0, 72(t1)\n    sd a7, 80(t1)\n    addi t0, zero, 2\n");
                source.push_str("    sd t0, 64(t1)\n");
            }
            GuestExecutionStatus::Normal
        };
        let status = status.as_u64();
        writeln!(source, "    addi t0, zero, {status}").unwrap();
        if matches!(self, Self::Normal) {
            source.push_str("    sd t0, 64(t1)\n");
        }
        source.push_str("    sd t0, 0(t1)\n    jalr zero, -4(t1)\n");
        source
    }
}
