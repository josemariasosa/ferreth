//! Final-image instruction and layout checks for the symbolic guest composer.

mod evm_return;
mod frame_input;
mod mload;
mod mstore;
mod word;

use crate::WordOp;

#[cfg(test)]
use crate::DecodedInstruction;
#[cfg(test)]
use alloy_primitives::U256;

use super::{
    guest::{
        GuestTerminalRoute, GUEST_STATE_ENCODED_SIZE, OUT_OF_GAS_EXCEPTION_CODE,
        PROVISIONAL_STACK_OVERFLOW_EXCEPTION_CODE, PROVISIONAL_STACK_UNDERFLOW_EXCEPTION_CODE,
    },
    memory::{
        validate_evm_stack_layout, validate_generated_code, FrameMemoryPartition, LayoutError,
        ENTRY_PC, METADATA_REGION, RV64_INSTRUCTION_SIZE,
    },
};

const BRANCH: u32 = 0x63;
const JALR: u32 = 0x67;
const JAL: u32 = 0x6f;

// RV64 register numbers and branch funct3 values in the generator contracts.
const ZERO: u32 = 0;
const RA: u32 = 1;
const T0: u32 = 5;
const T2: u32 = 7;
const S0: u32 = 8;
const S1: u32 = 9;
const BLTU: u32 = 6;
const BGEU: u32 = 7;

const STACK_DECREMENT: u32 = 0xfe04_8493; // addi s1, s1, -32
const LEAF_RETURN: u32 = 0x0000_8067; // jalr zero, 0(ra)

#[derive(Clone, Copy)]
#[cfg_attr(test, derive(Debug, PartialEq, Eq))]
pub(crate) enum Fragment {
    MeteredPush0,
    MeteredPush1(u8),
    MeteredWidePush { width: usize, expected: [u8; 32] },
    Gas,
    MeteredPop,
    MeteredDup(u8),
    MeteredSwap(u8),
    MeteredArithmetic(ArithmeticCore),
    MeteredWord(WordOp),
    Stop,
    Mload,
    Mstore,
    Return,
    Caller,
    CallValue,
    CallDataLoad,
    CallDataSize,
}

#[derive(Clone, Copy)]
#[cfg_attr(test, derive(Debug, PartialEq, Eq))]
pub(crate) enum ArithmeticCore {
    Add,
    Sub,
}

impl ArithmeticCore {
    fn words(self) -> &'static [u32; 34] {
        // Standalone core words at the accepted Phase 2.3b.1 revision.
        // See phase-2.3c-symbolic-arithmetic.md for the byte comparison.
        match self {
            Self::Add => &[
                0x0000_0e13,
                0x0005_3283,
                0x0005_b303,
                0x0062_83b3,
                0x0053_beb3,
                0x01c3_83b3,
                0x01c3_bf33,
                0x01ee_ee33,
                0x0076_3023,
                0x0085_3283,
                0x0085_b303,
                0x0062_83b3,
                0x0053_beb3,
                0x01c3_83b3,
                0x01c3_bf33,
                0x01ee_ee33,
                0x0076_3423,
                0x0105_3283,
                0x0105_b303,
                0x0062_83b3,
                0x0053_beb3,
                0x01c3_83b3,
                0x01c3_bf33,
                0x01ee_ee33,
                0x0076_3823,
                0x0185_3283,
                0x0185_b303,
                0x0062_83b3,
                0x0053_beb3,
                0x01c3_83b3,
                0x01c3_bf33,
                0x01ee_ee33,
                0x0076_3c23,
                0x0000_8067,
            ],
            Self::Sub => &[
                0x0000_0e13,
                0x0005_3283,
                0x0005_b303,
                0x4062_83b3,
                0x0062_beb3,
                0x41c3_82b3,
                0x0053_bf33,
                0x01ee_ee33,
                0x0056_3023,
                0x0085_3283,
                0x0085_b303,
                0x4062_83b3,
                0x0062_beb3,
                0x41c3_82b3,
                0x0053_bf33,
                0x01ee_ee33,
                0x0056_3423,
                0x0105_3283,
                0x0105_b303,
                0x4062_83b3,
                0x0062_beb3,
                0x41c3_82b3,
                0x0053_bf33,
                0x01ee_ee33,
                0x0056_3823,
                0x0185_3283,
                0x0185_b303,
                0x4062_83b3,
                0x0062_beb3,
                0x41c3_82b3,
                0x0053_bf33,
                0x01ee_ee33,
                0x0056_3c23,
                0x0000_8067,
            ],
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) enum PublisherLayout {
    Symbolic,
    SymbolicNormalUnderflowOutOfGas,
    SymbolicNormalOverflowOutOfGas,
    SymbolicNormalUnderflowOverflowOutOfGas,
}

/// The exact bytes and stop PCs accepted by the independent verifier.
///
/// Memory capacity is supplied at execution time via the host-owned immutable
/// `available_memory_words` metadata field, so one verified image is reusable
/// across any admissible EVM memory window. Only the verifier can construct
/// this binding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct VerifiedImage {
    bytes: Vec<u8>,
    publisher_pcs: Vec<u64>,
    resource_pc: Option<u64>,
    terminal_routes: Vec<Option<GuestTerminalRoute>>,
}

pub(crate) struct VerifiedExecutionParts {
    pub bytes: Vec<u8>,
    pub publisher_pcs: Vec<u64>,
    pub terminal_routes: Vec<Option<GuestTerminalRoute>>,
    pub resource_pc: Option<u64>,
    pub partition: FrameMemoryPartition,
}

// Derive final-image expectations from the original input, independently of
// the frontend's instruction identities, immediate values and boundaries.
fn expected_fragments_from_bytecode(bytecode: &[u8]) -> Result<Vec<Fragment>, String> {
    let mut fragments = Vec::new();
    let mut pc = 0usize;
    while pc < bytecode.len() {
        let offset = pc;
        let opcode = bytecode[pc];
        pc += 1;
        let fragment = match opcode {
            0x00 => Fragment::Stop,
            0x01 => Fragment::MeteredArithmetic(ArithmeticCore::Add),
            0x03 => Fragment::MeteredArithmetic(ArithmeticCore::Sub),
            0x10 => Fragment::MeteredWord(WordOp::Lt),
            0x11 => Fragment::MeteredWord(WordOp::Gt),
            0x12 => Fragment::MeteredWord(WordOp::Slt),
            0x14 => Fragment::MeteredWord(WordOp::Eq),
            0x15 => Fragment::MeteredWord(WordOp::Iszero),
            0x16 => Fragment::MeteredWord(WordOp::And),
            0x17 => Fragment::MeteredWord(WordOp::Or),
            0x19 => Fragment::MeteredWord(WordOp::Not),
            0x1b => Fragment::MeteredWord(WordOp::Shl),
            0x1c => Fragment::MeteredWord(WordOp::Shr),
            0x33 => Fragment::Caller,
            0x34 => Fragment::CallValue,
            0x35 => Fragment::CallDataLoad,
            0x36 => Fragment::CallDataSize,
            0x50 => Fragment::MeteredPop,
            0x51 => Fragment::Mload,
            0x52 => Fragment::Mstore,
            0x5a => Fragment::Gas,
            0x5f => Fragment::MeteredPush0,
            0x60 => {
                let byte = bytecode.get(pc).copied().unwrap_or(0);
                pc = pc.saturating_add(1);
                Fragment::MeteredPush1(byte)
            }
            0x61..=0x7f => {
                let width = usize::from(opcode - 0x5f);
                let tail = &bytecode[pc..];
                let supplied = width.min(tail.len());
                let mut expected = [0; 32];
                expected[32 - width..32 - width + supplied].copy_from_slice(&tail[..supplied]);
                pc = pc.saturating_add(width);
                Fragment::MeteredWidePush { width, expected }
            }
            0x80..=0x8f => Fragment::MeteredDup(opcode - 0x7f),
            0x90..=0x9f => Fragment::MeteredSwap(opcode - 0x8f),
            0xf3 => Fragment::Return,
            _ => {
                return Err(format!(
                    "unsupported opcode 0x{opcode:02x} at byte offset {offset}"
                ))
            }
        };
        fragments.push(fragment);
        if matches!(fragment, Fragment::Stop | Fragment::Return) {
            break;
        }
    }
    Ok(fragments)
}

impl VerifiedImage {
    pub(crate) fn from_bytecode(
        bytes: Vec<u8>,
        bytecode: &[u8],
        publisher_pcs: Vec<u64>,
    ) -> Result<Self, String> {
        let expected = expected_fragments_from_bytecode(bytecode)?;
        Self::verify_fragments(bytes, expected.into_iter(), publisher_pcs)
    }

    #[cfg(test)]
    pub(crate) fn new(
        bytes: Vec<u8>,
        fragments: impl Iterator<Item = Fragment> + Clone,
        publisher_pcs: Vec<u64>,
    ) -> Result<Self, String> {
        Self::verify_fragments(bytes, fragments, publisher_pcs)
    }

    fn verify_fragments(
        bytes: Vec<u8>,
        fragments: impl Iterator<Item = Fragment> + Clone,
        publisher_pcs: Vec<u64>,
    ) -> Result<Self, String> {
        let layout_error = |error: LayoutError| error.to_string();
        validate_generated_code(ENTRY_PC, bytes.len()).map_err(layout_error)?;
        validate_evm_stack_layout().map_err(layout_error)?;
        METADATA_REGION
            .validate_aligned_access(METADATA_REGION.start(), GUEST_STATE_ENCODED_SIZE, 8)
            .map_err(layout_error)?;

        // Derive publisher roles from the expected opcode layouts, independently
        // of the linker's publisher inventory, then check the actual words and PCs.
        let mut underflow = false;
        let mut overflow = false;
        let mut resource = false;
        let mut has_return = false;
        let mut has_word = false;
        let mut has_frame_input = false;
        for fragment in fragments.clone() {
            match fragment {
                Fragment::MeteredPush0
                | Fragment::MeteredPush1(_)
                | Fragment::MeteredWidePush { .. }
                | Fragment::Gas => overflow = true,
                Fragment::Caller | Fragment::CallValue | Fragment::CallDataSize => {
                    overflow = true;
                    has_frame_input = true;
                }
                Fragment::CallDataLoad => {
                    underflow = true;
                    has_frame_input = true;
                }
                Fragment::MeteredPop
                | Fragment::MeteredSwap(_)
                | Fragment::MeteredArithmetic(_) => underflow = true,
                Fragment::MeteredWord(_) => {
                    underflow = true;
                    has_word = true;
                }
                Fragment::MeteredDup(_) => {
                    underflow = true;
                    overflow = true;
                }
                Fragment::Return => {
                    underflow = true;
                    resource = true;
                    has_return = true;
                }
                Fragment::Mload | Fragment::Mstore => {
                    underflow = true;
                    resource = true;
                }
                Fragment::Stop => {}
            }
        }
        let layout = match (underflow, overflow) {
            (false, false) => PublisherLayout::Symbolic,
            (true, false) => PublisherLayout::SymbolicNormalUnderflowOutOfGas,
            (false, true) => PublisherLayout::SymbolicNormalOverflowOutOfGas,
            (true, true) => PublisherLayout::SymbolicNormalUnderflowOverflowOutOfGas,
        };
        let (return_pc, remaining_pcs) = if has_return {
            let (&pc, remaining) = publisher_pcs
                .split_last()
                .ok_or("missing RETURN publisher")?;
            (Some(pc), remaining)
        } else {
            (None, publisher_pcs.as_slice())
        };
        let (evm_pcs, resource_pc) = if resource {
            let (&resource_pc, evm_pcs) = remaining_pcs
                .split_last()
                .ok_or("missing resource publisher")?;
            (evm_pcs, Some(resource_pc))
        } else {
            (remaining_pcs, None)
        };
        verify_image(&bytes, fragments, layout, evm_pcs, resource_pc, return_pc)?;
        if resource_pc.is_some() || has_word || has_frame_input {
            verify_physical_pc_graph(&bytes)?;
        }
        let terminal_routes = [
            Some(GuestTerminalRoute::Stop),
            underflow.then_some(GuestTerminalRoute::Exception(
                PROVISIONAL_STACK_UNDERFLOW_EXCEPTION_CODE,
            )),
            overflow.then_some(GuestTerminalRoute::Exception(
                PROVISIONAL_STACK_OVERFLOW_EXCEPTION_CODE,
            )),
            (underflow || overflow)
                .then_some(GuestTerminalRoute::Exception(OUT_OF_GAS_EXCEPTION_CODE)),
        ]
        .into_iter()
        .flatten()
        .map(Some)
        .chain(resource.then_some(None))
        .chain(has_return.then_some(Some(GuestTerminalRoute::Return)))
        .collect();
        Ok(Self {
            bytes,
            publisher_pcs,
            resource_pc,
            terminal_routes,
        })
    }

    pub(crate) fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub(crate) fn publisher_pcs(&self) -> &[u64] {
        &self.publisher_pcs
    }

    pub(crate) fn into_execution_parts(
        self,
        partition: FrameMemoryPartition,
    ) -> VerifiedExecutionParts {
        VerifiedExecutionParts {
            bytes: self.bytes,
            publisher_pcs: self.publisher_pcs,
            terminal_routes: self.terminal_routes,
            resource_pc: self.resource_pc,
            partition,
        }
    }
}

/// Call after the ABI code-region check. Fragment kinds come from the requested
/// operations. Publisher PCs are the exact metadata the linker will return.
#[cfg(test)]
pub(crate) fn verify_final_image(
    bytes: &[u8],
    fragments: impl IntoIterator<Item = Fragment>,
    layout: PublisherLayout,
    publisher_pcs: &[u64],
) -> Result<(), String> {
    verify_image(bytes, fragments, layout, publisher_pcs, None, None)
}

fn verify_image(
    bytes: &[u8],
    fragments: impl IntoIterator<Item = Fragment>,
    layout: PublisherLayout,
    publisher_pcs: &[u64],
    resource_pc: Option<u64>,
    return_pc: Option<u64>,
) -> Result<(), String> {
    let (normal, overflow, underflow, oog) = match (layout, publisher_pcs) {
        (PublisherLayout::Symbolic, &[normal]) => (normal, None, None, None),
        (PublisherLayout::SymbolicNormalUnderflowOutOfGas, &[normal, underflow, oog]) => {
            (normal, None, Some(underflow), Some(oog))
        }
        (PublisherLayout::SymbolicNormalOverflowOutOfGas, &[normal, overflow, oog]) => {
            (normal, Some(overflow), None, Some(oog))
        }
        (
            PublisherLayout::SymbolicNormalUnderflowOverflowOutOfGas,
            &[normal, underflow, overflow, oog],
        ) => (normal, Some(overflow), Some(underflow), Some(oog)),
        _ => return Err("incorrect publisher count for guest layout".to_owned()),
    };
    let image = Image {
        bytes,
        base_pc: ENTRY_PC,
    };
    let mut pc = ENTRY_PC;
    for fragment in fragments {
        pc = if matches!(fragment, Fragment::Return) {
            let resource = resource_pc.ok_or("RETURN requires a resource publisher")?;
            let next = evm_return::verify_body(
                &image,
                pc,
                underflow.ok_or("missing RETURN underflow route")?,
                oog.ok_or("missing RETURN OOG route")?,
                resource,
                return_pc.ok_or("missing RETURN success route")?,
            )?;
            if next != normal {
                return Err("RETURN must end the opcode body".to_owned());
            }
            next
        } else if let Fragment::MeteredWord(op) = fragment {
            word::verify_body(
                &image,
                verify_charge(&image, pc, 3, oog.ok_or("missing word OOG route")?)?,
                op,
                underflow.ok_or("missing word underflow route")?,
            )?
        } else if matches!(fragment, Fragment::Mstore) {
            let resource = resource_pc.ok_or("MSTORE requires a resource publisher")?;
            let oog = oog.ok_or("MSTORE requires an OOG publisher")?;
            mstore::verify_body(
                &image,
                verify_charge(&image, pc, 3, oog)?,
                underflow.ok_or("MSTORE requires an underflow publisher")?,
                oog,
                resource,
            )?
        } else if matches!(fragment, Fragment::Mload) {
            let resource = resource_pc.ok_or("MLOAD requires a resource publisher")?;
            let oog = oog.ok_or("MLOAD requires an OOG publisher")?;
            mload::verify_body(
                &image,
                verify_charge(&image, pc, 3, oog)?,
                underflow.ok_or("MLOAD requires an underflow publisher")?,
                oog,
                resource,
            )?
        } else if matches!(fragment, Fragment::Caller | Fragment::CallValue) {
            let oog = oog.ok_or("frame input requires an OOG publisher")?;
            let overflow = overflow.ok_or("frame input requires an overflow publisher")?;
            let field_offset = match fragment {
                Fragment::Caller => 0x58,
                Fragment::CallValue => 0x78,
                _ => unreachable!(),
            };
            frame_input::verify_body(
                &image,
                verify_charge(&image, pc, 2, oog)?,
                field_offset,
                overflow,
            )?
        } else if matches!(fragment, Fragment::CallDataSize) {
            let oog = oog.ok_or("CALLDATASIZE requires an OOG publisher")?;
            let overflow = overflow.ok_or("CALLDATASIZE requires an overflow publisher")?;
            frame_input::verify_calldatasize_body(
                &image,
                verify_charge(&image, pc, 2, oog)?,
                overflow,
            )?
        } else if matches!(fragment, Fragment::CallDataLoad) {
            let oog = oog.ok_or("CALLDATALOAD requires an OOG publisher")?;
            let underflow = underflow.ok_or("CALLDATALOAD requires an underflow publisher")?;
            frame_input::verify_calldataload_body(
                &image,
                verify_charge(&image, pc, 3, oog)?,
                underflow,
            )?
        } else {
            fragment.verify(&image, pc, normal, overflow, underflow, oog)?
        };
    }
    let underflow = underflow.map(|entry| (entry, Publisher::Underflow));
    let overflow = overflow.map(|entry| (entry, Publisher::Overflow));
    let oog = oog.map(|entry| (entry, Publisher::OutOfGas));
    for (entry, publisher) in std::iter::once((normal, Publisher::Normal))
        .chain([underflow, overflow].into_iter().flatten())
        .chain(oog)
        .chain(resource_pc.map(|entry| (entry, Publisher::Resource)))
        .chain(return_pc.map(|entry| (entry, Publisher::Return)))
    {
        if entry != pc {
            return Err(format!(
                "{publisher:?} publisher PC {entry:#x}, expected {pc:#x}"
            ));
        }
        pc = publisher.verify(&image, pc)?;
    }
    if pc - ENTRY_PC != bytes.len() as u64 {
        return Err(format!(
            "unexpected image bytes after publisher end at {pc:#x}"
        ));
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Transfer {
    Jal { rd: u32 },
    Branch { funct3: u32, rs1: u32, rs2: u32 },
    LeafReturn,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct DeclaredTransfer {
    pub(crate) site_pc: u64,
    pub(crate) target_pc: u64,
    pub(crate) kind: Transfer,
}

/// Checks every control transfer in the fragment area against fragment-owned
/// declarations. The fixed-layout verifier remains the independent completeness
/// check for required sites, destinations, and arithmetic core identity.
pub(crate) fn verify_declared_transfers(
    bytes: &[u8],
    publisher_start: u64,
    declarations: &[DeclaredTransfer],
) -> Result<(), String> {
    let image = Image {
        bytes,
        base_pc: ENTRY_PC,
    };
    if !publisher_start.is_multiple_of(RV64_INSTRUCTION_SIZE) {
        return Err(format!(
            "publisher start {publisher_start:#x} is not four-byte aligned"
        ));
    }
    let body_bytes = publisher_start
        .checked_sub(ENTRY_PC)
        .and_then(|offset| usize::try_from(offset).ok())
        .ok_or_else(|| format!("publisher start {publisher_start:#x} precedes the image"))?;
    if body_bytes > bytes.len() || !body_bytes.is_multiple_of(4) {
        return Err(format!(
            "publisher start {publisher_start:#x} is outside the executable image"
        ));
    }

    let mut declarations = declarations.to_vec();
    declarations.sort_by_key(|declaration| declaration.site_pc);
    if declarations
        .windows(2)
        .any(|pair| pair[0].site_pc == pair[1].site_pc)
    {
        return Err("duplicate symbolic transfer declaration".to_owned());
    }
    for declaration in &declarations {
        if declaration.site_pc < ENTRY_PC || declaration.site_pc >= publisher_start {
            return Err(format!(
                "declared transfer site {:#x} is outside the fragment area",
                declaration.site_pc
            ));
        }
        if !declaration.site_pc.is_multiple_of(RV64_INSTRUCTION_SIZE) {
            return Err(format!(
                "declared transfer site {:#x} is not four-byte aligned",
                declaration.site_pc
            ));
        }
    }

    let mut next_declaration = 0;
    for offset in (0..body_bytes).step_by(4) {
        let pc = ENTRY_PC + offset as u64;
        let word = image.word(pc)?;
        if matches!(word & 0x7f, JAL | BRANCH | JALR) {
            let Some(declaration) = declarations.get(next_declaration) else {
                return Err(format!(
                    "unexpected control transfer {word:#010x} at {pc:#x}"
                ));
            };
            if declaration.site_pc != pc {
                return Err(format!(
                    "unexpected control transfer {word:#010x} at {pc:#x}"
                ));
            }
            image.verify_transfer(pc, word, &declaration.kind, declaration.target_pc)?;
            next_declaration += 1;
        } else if word & 3 != 3 || word & 0x1f == 0x1f {
            return Err(format!("unsupported instruction width at {pc:#x}"));
        }
    }
    if let Some(declaration) = declarations.get(next_declaration) {
        return Err(format!(
            "declared transfer site {:#x} is not an encoded control transfer",
            declaration.site_pc
        ));
    }
    Ok(())
}

impl Fragment {
    #[cfg(test)]
    pub(crate) fn from_decoded(
        instruction: &DecodedInstruction,
        bytecode: &[u8],
    ) -> Result<Self, String> {
        let check_source = |offset, opcode| {
            if bytecode.get(offset) == Some(&opcode) {
                Ok(())
            } else {
                Err("decoded instruction does not match source opcode".to_owned())
            }
        };
        Ok(match *instruction {
            DecodedInstruction::Stop { offset } => {
                check_source(offset, 0x00)?;
                Self::Stop
            }
            DecodedInstruction::Push {
                value,
                opcode,
                offset,
            } => {
                if !(0x5f..=0x7f).contains(&opcode) {
                    return Err("decoded PUSH opcode is invalid".to_owned());
                }
                check_source(offset, opcode)?;
                let tail = offset
                    .checked_add(1)
                    .and_then(|start| bytecode.get(start..))
                    .ok_or("decoded PUSH offset is out of bounds")?;
                let width = usize::from(opcode - 0x5f);
                let supplied = width.min(tail.len());
                let mut expected = [0; 32];
                expected[32 - width..32 - width + supplied].copy_from_slice(&tail[..supplied]);
                if value != U256::from_be_bytes(expected) {
                    return Err("decoded PUSH value does not match source immediate".to_owned());
                }
                match width {
                    0 => Self::MeteredPush0,
                    1 => Self::MeteredPush1(expected[31]),
                    _ => Self::MeteredWidePush { width, expected },
                }
            }
            DecodedInstruction::Add { offset } => {
                check_source(offset, 0x01)?;
                Self::MeteredArithmetic(ArithmeticCore::Add)
            }
            DecodedInstruction::Sub { offset } => {
                check_source(offset, 0x03)?;
                Self::MeteredArithmetic(ArithmeticCore::Sub)
            }
            DecodedInstruction::Pop { offset } => {
                check_source(offset, 0x50)?;
                Self::MeteredPop
            }
            DecodedInstruction::Word { op, offset } => {
                if bytecode.get(offset) != Some(&(op as u8)) {
                    return Err("decoded word operation does not match source opcode".to_owned());
                }
                Self::MeteredWord(op)
            }
            DecodedInstruction::Dup1 { offset } => {
                if bytecode.get(offset) != Some(&0x80) {
                    return Err("decoded DUP1 does not match source opcode".to_owned());
                }
                Self::MeteredDup(1)
            }
            DecodedInstruction::Dup { index, offset } => {
                let depth = bytecode
                    .get(offset)
                    .copied()
                    .filter(|opcode| (0x81..=0x8f).contains(opcode))
                    .map(|opcode| opcode - 0x7f)
                    .ok_or("decoded DUP does not match source opcode family")?;
                if index != depth {
                    return Err("decoded DUP index does not match source opcode".to_owned());
                }
                Self::MeteredDup(depth)
            }
            DecodedInstruction::Swap { index, offset } => {
                let distance = bytecode
                    .get(offset)
                    .copied()
                    .filter(|opcode| (0x90..=0x9f).contains(opcode))
                    .map(|opcode| opcode - 0x8f)
                    .ok_or("decoded SWAP does not match source opcode family")?;
                if index != distance {
                    return Err("decoded SWAP index does not match source opcode".to_owned());
                }
                Self::MeteredSwap(distance)
            }
            DecodedInstruction::Gas { offset } => {
                check_source(offset, 0x5a)?;
                Self::Gas
            }
            DecodedInstruction::Mload { offset } => {
                if bytecode.get(offset) != Some(&0x51) {
                    return Err("decoded MLOAD does not match source opcode".to_owned());
                }
                Self::Mload
            }
            DecodedInstruction::Mstore { offset } => {
                check_source(offset, 0x52)?;
                Self::Mstore
            }
            DecodedInstruction::Return { offset } => {
                check_source(offset, 0xf3)?;
                Self::Return
            }
            DecodedInstruction::Caller { offset } => {
                if bytecode.get(offset) != Some(&0x33) {
                    return Err("decoded CALLER does not match source opcode".to_owned());
                }
                Self::Caller
            }
            DecodedInstruction::CallValue { offset } => {
                if bytecode.get(offset) != Some(&0x34) {
                    return Err("decoded CALLVALUE does not match source opcode".to_owned());
                }
                Self::CallValue
            }
            DecodedInstruction::CallDataLoad { offset } => {
                if bytecode.get(offset) != Some(&0x35) {
                    return Err("decoded CALLDATALOAD does not match source opcode".to_owned());
                }
                Self::CallDataLoad
            }
            DecodedInstruction::CallDataSize { offset } => {
                if bytecode.get(offset) != Some(&0x36) {
                    return Err("decoded CALLDATASIZE does not match source opcode".to_owned());
                }
                Self::CallDataSize
            }
        })
    }

    fn verify(
        self,
        image: &Image<'_>,
        start: u64,
        normal: u64,
        overflow: Option<u64>,
        underflow: Option<u64>,
        oog: Option<u64>,
    ) -> Result<u64, String> {
        let (fragment, cost) = match self {
            Self::MeteredPush0 => (BodyLayout::SmallPush(0), Some(2)),
            Self::MeteredPush1(expected) => (BodyLayout::SmallPush(expected), Some(3)),
            Self::MeteredWidePush { width, expected } => {
                (BodyLayout::WidePush { width, expected }, Some(3))
            }
            Self::Gas => (BodyLayout::Gas, Some(2)),
            Self::MeteredPop => (BodyLayout::Pop, Some(2)),
            Self::MeteredDup(depth) => {
                if !(1..=16).contains(&depth) {
                    return Err("invalid DUP depth".to_owned());
                }
                (BodyLayout::Dup(depth), Some(3))
            }
            Self::MeteredSwap(distance) => {
                if !(1..=16).contains(&distance) {
                    return Err("invalid SWAP index".to_owned());
                }
                (BodyLayout::Swap(distance), Some(3))
            }
            Self::MeteredArithmetic(_) => (BodyLayout::Arithmetic, Some(3)),
            Self::MeteredWord(_) => {
                return Err("word operation requires independent body verification".to_owned())
            }
            Self::Stop => (BodyLayout::Stop, None),
            Self::Return => return Err("RETURN requires a verified memory window".to_owned()),
            Self::Mload => return Err("MLOAD requires a verified memory window".to_owned()),
            Self::Mstore => return Err("MSTORE requires a verified memory window".to_owned()),
            Self::Caller | Self::CallValue | Self::CallDataLoad | Self::CallDataSize => {
                return Err("frame input requires independent body verification".to_owned())
            }
        };
        let start = match cost {
            Some(cost) => verify_charge(
                image,
                start,
                cost,
                oog.ok_or("fragment requires an OOG publisher")?,
            )?,
            None => start,
        };
        // Word indices below are relative to the post-charge body. ADD/SUB each embed a
        // 34-word leaf core after the nine-word wrapper.
        let words = match fragment {
            BodyLayout::SmallPush(_) | BodyLayout::Gas => 11,
            BodyLayout::WidePush { .. } => 54,
            BodyLayout::Pop => 4,
            BodyLayout::Dup(depth) => 16 + u64::from(depth != 1),
            BodyLayout::Swap(_) => 20,
            BodyLayout::Stop => 1,
            BodyLayout::Arithmetic => 9 + 34,
        };
        let next = pc_at_word(start, words)?;
        let overflow = || overflow.ok_or("fragment requires an overflow publisher");
        let underflow = || underflow.ok_or("fragment requires an underflow publisher");
        match fragment {
            BodyLayout::SmallPush(expected) => image.verify_block(
                start,
                words,
                &[
                    Site::fixed(0, 0x0000_82b7), // lui t0, 8
                    Site::fixed(1, 0x0054_02b3), // add t0, s0, t0
                    Site::branch(2, BGEU, S1, T0, pc_at_word(start, 10)?),
                    Site::fixed(3, (u32::from(expected) << 20) | 0x0000_0293), // addi t0, zero, imm
                    Site::fixed(4, 0x0054_b023),                               // sd t0, 0(s1)
                    Site::fixed(5, 0x0004_b423),                               // sd zero, 8(s1)
                    Site::fixed(6, 0x0004_b823),                               // sd zero, 16(s1)
                    Site::fixed(7, 0x0004_bc23),                               // sd zero, 24(s1)
                    Site::fixed(8, 0x0204_8493),                               // addi s1, s1, 32
                    Site::jal(9, ZERO, next),
                    Site::jal(10, ZERO, overflow()?),
                ],
            ),
            BodyLayout::WidePush { width, expected } => {
                image.verify_block(
                    start,
                    words,
                    &[
                        Site::fixed(0, 0x0000_82b7), // lui t0, 8
                        Site::fixed(1, 0x0054_02b3), // add t0, s0, t0
                        Site::branch(2, BGEU, S1, T0, pc_at_word(start, 53)?),
                        Site::fixed(51, 0x0204_8493), // addi s1, s1, 32
                        Site::jal(52, ZERO, next),
                        Site::jal(53, ZERO, overflow()?),
                    ],
                )?;
                verify_wide_push_value(image, start, width, expected)
            }
            BodyLayout::Gas => image.verify_block(
                start,
                words,
                &[
                    Site::fixed(0, 0x0000_82b7), // lui t0, 8
                    Site::fixed(1, 0x0054_02b3), // add t0, s0, t0
                    Site::branch(2, BGEU, S1, T0, pc_at_word(start, 10)?),
                    Site::fixed(3, 0x0203_3283), // ld t0, 32(t1)
                    Site::fixed(4, 0x0054_b023), // sd t0, 0(s1)
                    Site::fixed(5, 0x0004_b423), // sd zero, 8(s1)
                    Site::fixed(6, 0x0004_b823), // sd zero, 16(s1)
                    Site::fixed(7, 0x0004_bc23), // sd zero, 24(s1)
                    Site::fixed(8, 0x0204_8493), // addi s1, s1, 32
                    Site::jal(9, ZERO, next),
                    Site::jal(10, ZERO, overflow()?),
                ],
            ),
            BodyLayout::Pop => image.verify_block(
                start,
                words,
                &[
                    Site::branch(0, BGEU, S0, S1, pc_at_word(start, 3)?),
                    Site::fixed(1, STACK_DECREMENT),
                    Site::jal(2, ZERO, next),
                    Site::jal(3, ZERO, underflow()?),
                ],
            ),
            BodyLayout::Dup(depth) => {
                let extra = u64::from(depth != 1);
                let underflow_site = pc_at_word(start, words - 2)?;
                let mut sites = if depth == 1 {
                    vec![Site::branch(0, BGEU, S0, S1, underflow_site)]
                } else {
                    vec![
                        // addi t0, s0, byte depth threshold
                        Site::fixed(0, ((u32::from(depth) * 32) << 20) | 0x0004_0293),
                        Site::branch(1, BLTU, S1, T0, underflow_site),
                    ]
                };
                sites.extend([
                    Site::fixed(extra + 1, 0x0000_82b7), // lui t0, 8
                    Site::fixed(extra + 2, 0x0054_02b3), // add t0, s0, t0
                    Site::branch(extra + 3, BGEU, S1, T0, pc_at_word(start, words - 1)?),
                ]);
                // Independently encode the expected aligned loads. The indexed
                // source is d slots below next-free, with four increasing limbs.
                for (limb, register) in [6, 7, 28, 29].into_iter().enumerate() {
                    let displacement = -(i32::from(depth) * 32) + limb as i32 * 8;
                    let immediate = (displacement as u32 & 0xfff) << 20;
                    sites.push(Site::fixed(
                        extra + 4 + limb as u64,
                        immediate | 0x0004_b003 | (register << 7),
                    ));
                }
                sites.extend([
                    Site::fixed(extra + 8, 0x0064_b023),  // sd t1, 0(s1)
                    Site::fixed(extra + 9, 0x0074_b423),  // sd t2, 8(s1)
                    Site::fixed(extra + 10, 0x01c4_b823), // sd t3, 16(s1)
                    Site::fixed(extra + 11, 0x01d4_bc23), // sd t4, 24(s1)
                    Site::fixed(extra + 12, 0x0204_8493), // addi s1, s1, 32
                    Site::jal(extra + 13, ZERO, next),
                    Site::jal(extra + 14, ZERO, underflow()?),
                    Site::jal(extra + 15, ZERO, overflow()?),
                ]);
                image.verify_block(start, words, &sites)
            }
            BodyLayout::Swap(distance) => {
                let required = (u32::from(distance) + 1) * 32;
                let mut sites = vec![
                    Site::fixed(0, (required << 20) | 0x0004_0293),
                    Site::branch(1, BLTU, S1, T0, pc_at_word(start, 19)?),
                ];
                for limb in 0..4 {
                    let top = (limb * 8 - 32) as u32 & 0xfff;
                    let other = (limb * 8 - required as i32) as u32 & 0xfff;
                    let site = 2 + 4 * limb as u64;
                    // LD t1, top(s1); LD t2, other(s1); SD t2, top(s1); SD t1, other(s1).
                    sites.extend([
                        Site::fixed(site, (top << 20) | 0x0004_b303),
                        Site::fixed(site + 1, (other << 20) | 0x0004_b383),
                        Site::fixed(
                            site + 2,
                            ((top >> 5) << 25) | 0x0074_b023 | ((top & 31) << 7),
                        ),
                        Site::fixed(
                            site + 3,
                            ((other >> 5) << 25) | 0x0064_b023 | ((other & 31) << 7),
                        ),
                    ]);
                }
                sites.extend([Site::jal(18, ZERO, next), Site::jal(19, ZERO, underflow()?)]);
                image.verify_block(start, words, &sites)
            }
            BodyLayout::Arithmetic => image.verify_block(
                start,
                words,
                &[
                    Site::branch(1, BLTU, S1, T0, pc_at_word(start, 8)?),
                    Site::jal(5, RA, pc_at_word(start, 9)?),
                    Site::fixed(6, STACK_DECREMENT), // The call's PC+4.
                    Site::jal(7, ZERO, next),
                    Site::jal(8, ZERO, underflow()?),
                    Site::fixed(words - 1, LEAF_RETURN),
                ],
            ),
            BodyLayout::Stop if next == normal => {
                image.verify_block(start, words, &[Site::jal(0, ZERO, normal)])
            }
            BodyLayout::Stop => Err(format!(
                "STOP at {start:#x} must precede the normal publisher"
            )),
        }?;
        if let Self::MeteredArithmetic(core) = self {
            // This contract is independent of resolved labels and declarations.
            // Require the preflight and pointer setup as well as the leaf bytes.
            for (index, expected) in [
                (0, 0x0404_0293), // addi t0, s0, 64
                (2, 0xfe04_8513), // addi a0, s1, -32
                (3, 0xfc04_8593), // addi a1, s1, -64
                (4, 0xfc04_8613), // addi a2, s1, -64
            ]
            .into_iter()
            .chain((9..).zip(core.words().iter().copied()))
            {
                let pc = pc_at_word(start, index)?;
                let word = image.word(pc)?;
                if word != expected {
                    return Err(format!(
                        "arithmetic at {pc:#x}: word {word:#010x}, expected {expected:#010x}"
                    ));
                }
            }
        }
        Ok(next)
    }
}

enum BodyLayout {
    SmallPush(u8),
    WidePush { width: usize, expected: [u8; 32] },
    Gas,
    Pop,
    Dup(u8),
    Swap(u8),
    Arithmetic,
    Stop,
}

fn verify_wide_push_value(
    image: &Image<'_>,
    start: u64,
    width: usize,
    expected: [u8; 32],
) -> Result<(), String> {
    const STORES: [u32; 4] = [0x0054_b023, 0x0054_b423, 0x0054_b823, 0x0054_bc23];
    for (limb, store) in STORES.into_iter().enumerate() {
        let pc = pc_at_word(start, 3 + 12 * limb as u64)?;
        let mut value = push_chunk(image, pc, width, 0x0000_0293, 511)?; // addi x5, x0, imm
        for index in (1..11).step_by(2) {
            let shift_pc = pc_at_word(pc, index)?;
            if image.word(shift_pc)? != 0x00b2_9293 {
                // slli x5, x5, 11
                return Err(format!("invalid PUSH{width} shift at {shift_pc:#x}"));
            }
            let chunk = push_chunk(image, pc_at_word(pc, index + 1)?, width, 0x0002_8293, 2047)?;
            value = (value << 11) | chunk;
        }
        let store_pc = pc_at_word(pc, 11)?;
        if image.word(store_pc)? != store {
            return Err(format!("invalid PUSH{width} store at {store_pc:#x}"));
        }
        let end = 32 - limb * 8;
        if value.to_be_bytes() != expected[end - 8..end] {
            return Err(format!(
                "incorrect PUSH{width} value for limb {limb} at {pc:#x}"
            ));
        }
    }
    Ok(())
}

fn push_chunk(
    image: &Image<'_>,
    pc: u64,
    width: usize,
    instruction: u32,
    max: i32,
) -> Result<u64, String> {
    let word = image.word(pc)?;
    let immediate = (word as i32) >> 20;
    if word & 0x000f_ffff != instruction || !(0..=max).contains(&immediate) {
        return Err(format!(
            "invalid PUSH{width} ADDI chunk at {pc:#x}: {word:#010x}"
        ));
    }
    Ok(immediate as u64)
}

fn verify_charge(image: &Image<'_>, start: u64, cost: u32, oog: u64) -> Result<u64, String> {
    image.verify_block(
        start,
        8,
        &[
            Site::fixed(0, 0x8004_0313),                // addi t1, s0, -2048
            Site::fixed(1, 0x8003_0313),                // addi t1, t1, -2048
            Site::fixed(2, 0x0203_3283),                // ld t0, 32(t1)
            Site::fixed(3, (cost << 20) | 0x0000_0393), // addi t2, zero, cost
            Site::branch(4, BGEU, T0, T2, pc_at_word(start, 6)?),
            Site::jal(5, ZERO, oog),
            Site::fixed(6, 0x4072_82b3), // sub t0, t0, t2
            Site::fixed(7, 0x0253_3023), // sd t0, 32(t1)
        ],
    )?;
    pc_at_word(start, 8)
}

#[derive(Debug)]
enum Publisher {
    Normal,
    Overflow,
    Underflow,
    OutOfGas,
    Resource,
    Return,
}

impl Publisher {
    fn verify(self, image: &Image<'_>, start: u64) -> Result<u64, String> {
        // ADR-001: t1 = s0 - 4096, then store final_s1 at metadata + 16.
        const PREFIX: [u32; 3] = [0x8004_0313, 0x8003_0313, 0x0093_3823];
        // Code at metadata + 8, status at metadata + 0, then the sentinel JALR.
        let prefix = if matches!(self, Self::Resource) {
            // Compute the metadata base without publishing final s1.
            &PREFIX[..2]
        } else {
            &PREFIX
        };
        let tail: &[u32] = match self {
            Self::Resource => &[
                0x0010_0293,
                0x03f2_9293, // capacity tag
                0x00b2_e2b3,
                0x0253_3823, // OR with requested words; sd to +0x30
                0xffc3_0067, // sentinel
            ],
            Self::Return => &[
                0x0203_3283,
                0x0253_3423,
                0x04a3_3423,
                0x0513_3823,
                0x0020_0293,
                0x0453_3023,
                0x0010_0293,
                0x0053_3023,
                0xffc3_0067,
            ],
            Self::Normal => &[
                0x0203_3283,
                0x0253_3423,
                0x0010_0293,
                0x0453_3023,
                0x0053_3023,
                0xffc3_0067,
            ],
            Self::Overflow | Self::Underflow | Self::OutOfGas => &[
                match self {
                    Self::Overflow => 0x0010_0293,
                    Self::Underflow => 0x0020_0293,
                    Self::OutOfGas => 0x0030_0293,
                    Self::Normal | Self::Resource | Self::Return => unreachable!(),
                },
                0x0053_3423,
                0x0203_3023,
                0x0203_3423,
                0x0020_0293,
                0x0053_3023,
                0xffc3_0067,
            ],
        };
        for (index, &expected) in prefix.iter().chain(tail).enumerate() {
            let pc = pc_at_word(start, index as u64)?;
            let word = image.word(pc)?;
            if word != expected {
                return Err(format!(
                    "{self:?} publisher at {pc:#x}: word {word:#010x}, expected {expected:#010x}"
                ));
            }
        }
        pc_at_word(start, (prefix.len() + tail.len()) as u64)
    }
}

struct Site {
    index: u64,
    instruction: Expected,
}

enum Expected {
    Transfer { kind: Transfer, target_pc: u64 },
    Fixed(u32),
}

impl Site {
    fn fixed(index: u64, word: u32) -> Self {
        Self {
            index,
            instruction: Expected::Fixed(word),
        }
    }

    fn jal(index: u64, rd: u32, target_pc: u64) -> Self {
        Self {
            index,
            instruction: Expected::Transfer {
                kind: Transfer::Jal { rd },
                target_pc,
            },
        }
    }

    fn branch(index: u64, funct3: u32, rs1: u32, rs2: u32, target_pc: u64) -> Self {
        Self {
            index,
            instruction: Expected::Transfer {
                kind: Transfer::Branch { funct3, rs1, rs2 },
                target_pc,
            },
        }
    }
}

struct Image<'a> {
    bytes: &'a [u8],
    base_pc: u64,
}

impl Image<'_> {
    fn word(&self, pc: u64) -> Result<u32, String> {
        if !pc.is_multiple_of(RV64_INSTRUCTION_SIZE) {
            return Err(format!("PC {pc:#x} is not four-byte aligned"));
        }
        pc.checked_sub(self.base_pc)
            .and_then(|offset| usize::try_from(offset).ok())
            .and_then(|offset| self.bytes.get(offset..))
            .and_then(|bytes| bytes.first_chunk().copied())
            .map(u32::from_le_bytes)
            .ok_or_else(|| format!("full word at PC {pc:#x} is outside the executable image"))
    }

    fn verify_block(&self, start: u64, words: u64, sites: &[Site]) -> Result<(), String> {
        if sites.windows(2).any(|pair| pair[0].index >= pair[1].index)
            || sites.last().is_some_and(|site| site.index >= words)
        {
            return Err(format!(
                "invalid or duplicated site declaration in fragment at {start:#x}"
            ));
        }
        let mut sites = sites.iter().peekable();
        for index in 0..words {
            let pc = pc_at_word(start, index)?;
            let word = self.word(pc)?;
            if let Some(site) = sites.next_if(|site| site.index == index) {
                match &site.instruction {
                    Expected::Transfer { kind, target_pc } => {
                        self.verify_transfer(pc, word, kind, *target_pc)?
                    }
                    Expected::Fixed(expected) if word == *expected => (),
                    Expected::Fixed(expected) => {
                        return Err(format!(
                            "at {pc:#x}: word {word:#010x}, expected {expected:#010x}"
                        ))
                    }
                }
            } else if matches!(word & 0x7f, JAL | BRANCH | JALR) {
                return Err(format!(
                    "unexpected control transfer {word:#010x} at {pc:#x}"
                ));
            } else if word & 3 != 3 || word & 0x1f == 0x1f {
                return Err(format!("unsupported instruction width at {pc:#x}"));
            }
        }
        Ok(())
    }

    fn verify_transfer(
        &self,
        pc: u64,
        word: u32,
        kind: &Transfer,
        target_pc: u64,
    ) -> Result<(), String> {
        if *kind == Transfer::LeafReturn {
            if word != LEAF_RETURN {
                return Err(format!(
                    "at {pc:#x}: word {word:#010x}, expected leaf return"
                ));
            }
            let call_pc = target_pc
                .checked_sub(RV64_INSTRUCTION_SIZE)
                .ok_or_else(|| format!("invalid leaf return anchor {target_pc:#x}"))?;
            let (call, displacement) = decode_transfer(call_pc, self.word(call_pc)?)?;
            let leaf = call_pc
                .checked_add_signed(i64::from(displacement))
                .ok_or_else(|| format!("invalid leaf call at {call_pc:#x}"))?;
            if call != (Transfer::Jal { rd: RA })
                || pc_at_word(leaf, 33)? != pc
                || self.word(target_pc)? != STACK_DECREMENT
            {
                return Err(format!("invalid leaf return anchor {target_pc:#x}"));
            }
            // The fixed layout also identifies the required entry and call sites
            // without using these declarations.
            return Ok(());
        }
        let (actual, displacement) = decode_transfer(pc, word)?;
        if actual != *kind {
            return Err(format!("at {pc:#x}: {actual:?}, expected {kind:?}"));
        }
        let target = pc
            .checked_add_signed(i64::from(displacement))
            .ok_or_else(|| {
                format!("target address overflow at {pc:#x} with displacement {displacement}")
            })?;
        self.word(target)
            .map_err(|error| format!("transfer at {pc:#x}: {error}"))?;
        if target != target_pc {
            return Err(format!(
                "transfer at {pc:#x} targets {target:#x}, expected {target_pc:#x}"
            ));
        }
        Ok(())
    }
}

fn pc_at_word(start: u64, index: u64) -> Result<u64, String> {
    index
        .checked_mul(RV64_INSTRUCTION_SIZE)
        .and_then(|offset| start.checked_add(offset))
        .ok_or_else(|| format!("instruction address overflow from {start:#x} at word {index}"))
}

fn decode_transfer(pc: u64, word: u32) -> Result<(Transfer, i32), String> {
    let opcode = word & 0x7f;
    let (kind, immediate, bits) = match opcode {
        JAL => (
            Transfer::Jal {
                rd: (word >> 7) & 0x1f,
            },
            ((word >> 31) << 20)
                | (word & 0xff000)
                | (((word >> 20) & 1) << 11)
                | (((word >> 21) & 0x3ff) << 1),
            21,
        ),
        BRANCH => (
            Transfer::Branch {
                funct3: (word >> 12) & 7,
                rs1: (word >> 15) & 0x1f,
                rs2: (word >> 20) & 0x1f,
            },
            ((word >> 31) << 12)
                | (((word >> 7) & 1) << 11)
                | (((word >> 25) & 0x3f) << 5)
                | (((word >> 8) & 0xf) << 1),
            13,
        ),
        _ => {
            return Err(format!(
                "unexpected opcode {opcode:#04x} at declared transfer {pc:#x}"
            ))
        }
    };
    let shift = 32 - bits;
    Ok((kind, ((immediate << shift) as i32) >> shift))
}

// Exact block validation establishes the allowed indirect transfers before
// this pass. Resolve each private leaf to its unique call's continuation,
// then count incoming edges over physical word addresses.
fn verify_physical_pc_graph(bytes: &[u8]) -> Result<(), String> {
    use super::memory::EXIT_PC;
    let image = Image {
        bytes,
        base_pc: ENTRY_PC,
    };
    let count = bytes.len() / 4;
    let mut returns = vec![None; count];
    let word_index = |pc| {
        image.word(pc)?;
        Ok::<_, String>(((pc - ENTRY_PC) / 4) as usize)
    };
    let target = |pc: u64, displacement: i32| {
        pc.checked_add_signed(i64::from(displacement))
            .ok_or_else(|| "control transfer PC overflow".to_owned())
    };
    for (index, word) in bytes.as_chunks::<4>().0.iter().enumerate() {
        let word = u32::from_le_bytes(*word);
        if word & 0x7f == JAL && (word >> 7) & 31 == RA {
            let pc = pc_at_word(ENTRY_PC, index as u64)?;
            let (_, displacement) = decode_transfer(pc, word)?;
            let leaf = target(pc, displacement)?;
            let leaf_return = word_index(pc_at_word(leaf, 33)?)?;
            if image.word(pc_at_word(leaf, 33)?)? != LEAF_RETURN
                || returns[leaf_return].replace(index + 1).is_some()
            {
                return Err("physical PC graph has an invalid or shared leaf return".to_owned());
            }
        }
    }
    let mut edges = vec![[None; 2]; count];
    let mut incoming = vec![0u32; count];
    for (index, word) in bytes.as_chunks::<4>().0.iter().enumerate() {
        let word = u32::from_le_bytes(*word);
        let pc = pc_at_word(ENTRY_PC, index as u64)?;
        edges[index] = match word & 0x7f {
            JAL | BRANCH => {
                let (_, displacement) = decode_transfer(pc, word)?;
                let taken = word_index(target(pc, displacement)?)?;
                [Some(taken), (word & 0x7f == BRANCH).then_some(index + 1)]
            }
            JALR if word == LEAF_RETURN => [
                Some(returns[index].ok_or("physical PC graph has an unmatched leaf return")?),
                None,
            ],
            // The preceding publisher word checks establish t1 as metadata base.
            JALR if word == 0xffc3_0067 && METADATA_REGION.start() - 4 == EXIT_PC => [None; 2],
            JALR => return Err("unexpected indirect transfer in physical PC graph".to_owned()),
            _ => [Some(index + 1), None],
        };
        for successor in edges[index].into_iter().flatten() {
            *incoming
                .get_mut(successor)
                .ok_or("physical PC edge leaves image")? += 1;
        }
    }
    let mut roots: Vec<_> = incoming
        .iter()
        .enumerate()
        .filter_map(|(index, &degree)| (degree == 0).then_some(index))
        .collect();
    let mut visited = 0;
    while let Some(index) = roots.pop() {
        visited += 1;
        for successor in edges[index].into_iter().flatten() {
            incoming[successor] -= 1;
            if incoming[successor] == 0 {
                roots.push(successor);
            }
        }
    }
    if visited != count {
        return Err("cycle in physical PC graph".to_owned());
    }
    Ok(())
}

#[cfg(test)]
mod tests;
