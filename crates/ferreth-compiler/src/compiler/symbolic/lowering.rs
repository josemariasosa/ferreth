//! Lower admitted EVM instructions to occurrence-specific symbolic fragments.

use crate::{
    evm::opcodes::push_width,
    rv64::{
        opcodes::{
            add::generate_symbolic_add,
            dup::generate_symbolic_dup,
            evm_return::generate_symbolic_return,
            frame_input::{
                generate_symbolic_calldataload, generate_symbolic_calldatasize,
                generate_symbolic_caller, generate_symbolic_callvalue,
            },
            gas::generate_symbolic_gas,
            mload::generate_symbolic_mload,
            mstore::generate_symbolic_mstore,
            pop::generate_symbolic_pop,
            push::{emit_symbolic_wide_push, generate_symbolic_push0, generate_symbolic_push1},
            sub::generate_symbolic_sub,
            swap::generate_symbolic_swap,
            word::generate_symbolic_word,
        },
        verify::{Fragment, Transfer},
    },
    DecodedInstruction,
};

use super::{ExternalDeclaration, PublisherRole, SymbolicFragment};

pub(super) fn lower_decoded(
    bytecode: &[u8],
    instructions: &[DecodedInstruction],
) -> Vec<SymbolicFragment> {
    instructions
        .iter()
        .enumerate()
        .map(|(index, instruction)| {
            let next = index + 1;
            let continuation = || match instructions.get(next) {
                Some(DecodedInstruction::Stop { .. }) => "guest_stop".to_owned(),
                Some(DecodedInstruction::Push { opcode, .. }) => {
                    let width = push_width(*opcode).expect("decoded PUSH opcode");
                    format!("guest_push{width}_{next}")
                }
                Some(DecodedInstruction::Return { .. }) => format!("guest_return_{next}"),
                Some(DecodedInstruction::Mstore { .. }) => format!("guest_mstore_{next}"),
                Some(DecodedInstruction::Mload { .. }) => format!("guest_mload_{next}"),
                Some(DecodedInstruction::Gas { .. }) => format!("guest_gas_{next}"),
                Some(DecodedInstruction::Caller { .. }) => format!("guest_caller_{next}"),
                Some(DecodedInstruction::CallValue { .. }) => format!("guest_callvalue_{next}"),
                Some(DecodedInstruction::CallDataLoad { .. }) => {
                    format!("guest_calldataload_{next}")
                }
                Some(DecodedInstruction::CallDataSize { .. }) => {
                    format!("guest_calldatasize_{next}")
                }
                Some(DecodedInstruction::Pop { .. }) => format!("guest_pop_{next}"),
                Some(DecodedInstruction::Dup1 { .. }) => format!("guest_dup1_{next}"),
                Some(DecodedInstruction::Dup { index, .. }) => format!("guest_dup{index}_{next}"),
                Some(DecodedInstruction::Swap { index, .. }) => format!("guest_swap{index}_{next}"),
                Some(DecodedInstruction::Add { .. } | DecodedInstruction::Sub { .. }) => {
                    format!("guest_arithmetic_{next}")
                }
                Some(DecodedInstruction::Word { .. }) => format!("guest_word_{next}"),
                None => PublisherRole::Normal.label().to_owned(),
            };
            match instruction {
                DecodedInstruction::Stop { .. } => stop_fragment(),
                DecodedInstruction::Push { opcode: 0x5f, .. } => generate_symbolic_push0(index),
                DecodedInstruction::Push {
                    value,
                    opcode: 0x60,
                    offset,
                } => {
                    // Read the verification byte independently of the decoded value.
                    let expected = bytecode.get(offset + 1).copied().unwrap_or(0);
                    generate_symbolic_push1(value.to::<u8>(), expected, index)
                }
                DecodedInstruction::Push {
                    value,
                    opcode,
                    offset,
                } => {
                    // Place the supplied bytes at the start of the nominal
                    // immediate, leaving missing trailing bytes zero.
                    let width = push_width(*opcode).expect("decoded PUSH opcode");
                    let tail = &bytecode[offset + 1..];
                    let mut expected = [0; 32];
                    let supplied = tail.len().min(width);
                    let start = expected.len() - width;
                    expected[start..start + supplied].copy_from_slice(&tail[..supplied]);
                    let entry = format!("guest_push{width}_{index}");
                    let (source, external, local) =
                        emit_symbolic_wide_push(*value, &entry, &continuation());
                    SymbolicFragment::new(
                        source,
                        entry,
                        external,
                        local,
                        Fragment::MeteredWidePush { width, expected },
                    )
                }
                DecodedInstruction::Add { .. } => generate_symbolic_add(index, continuation()),
                DecodedInstruction::Sub { .. } => generate_symbolic_sub(index, continuation()),
                DecodedInstruction::Word { op, .. } => {
                    generate_symbolic_word(index, *op, continuation())
                }
                DecodedInstruction::Return { .. } => generate_symbolic_return(index),
                DecodedInstruction::Mstore { .. } => {
                    generate_symbolic_mstore(index, continuation())
                }
                DecodedInstruction::Mload { .. } => generate_symbolic_mload(index, continuation()),
                DecodedInstruction::Gas { .. } => generate_symbolic_gas(index, continuation()),
                DecodedInstruction::Caller { .. } => {
                    generate_symbolic_caller(index, continuation())
                }
                DecodedInstruction::CallValue { .. } => {
                    generate_symbolic_callvalue(index, continuation())
                }
                DecodedInstruction::CallDataLoad { .. } => {
                    generate_symbolic_calldataload(index, continuation())
                }
                DecodedInstruction::CallDataSize { .. } => {
                    generate_symbolic_calldatasize(index, continuation())
                }
                DecodedInstruction::Pop { .. } => generate_symbolic_pop(index, continuation()),
                DecodedInstruction::Dup1 { .. } => generate_symbolic_dup(index, 1, continuation()),
                DecodedInstruction::Dup { index: depth, .. } => {
                    generate_symbolic_dup(index, *depth, continuation())
                }
                DecodedInstruction::Swap {
                    index: distance, ..
                } => generate_symbolic_swap(index, *distance, continuation()),
            }
        })
        .collect()
}

pub(super) fn stop_fragment() -> SymbolicFragment {
    let entry = "guest_stop";
    let role = PublisherRole::Normal;
    SymbolicFragment::new(
        format!("{entry}:\n    jal zero, {}\n", role.label()),
        entry.to_owned(),
        vec![ExternalDeclaration {
            site_word: 0,
            role,
            kind: Transfer::Jal { rd: 0 },
        }],
        Vec::new(),
        Fragment::Stop,
    )
}
