//! Single-image composition for generated symbolic RV64 fragments.

use std::collections::HashSet;

use asm_rs::{Arch, Assembler, AssemblyResult};

use super::{assembly_error, verification_error, CompileError, CompiledRv64Program, Publisher};
use crate::rv64::opcodes::evm_return::generate_symbolic_return;
use crate::{
    decode_detailed,
    evm::opcodes::push_width,
    rv64::{
        memory::{
            validate_generated_code, EvmMemoryWindow, ENTRY_PC, RV64_INSTRUCTION_SIZE,
            UNASSIGNED_REGION,
        },
        opcodes::{
            add::generate_symbolic_add,
            dup::generate_symbolic_dup,
            gas::generate_symbolic_gas,
            mload::generate_symbolic_mload,
            mstore::generate_symbolic_mstore,
            pop::generate_symbolic_pop,
            push::{emit_symbolic_wide_push, generate_symbolic_push0, generate_symbolic_push1},
            sub::generate_symbolic_sub,
            swap::generate_symbolic_swap,
            word::generate_symbolic_word,
        },
        verify::{verify_declared_transfers, DeclaredTransfer, Fragment, Transfer, VerifiedImage},
    },
    DecodedInstruction,
};

#[cfg(test)]
use crate::rv64::opcodes::dup::generate_symbolic_dup1;
#[cfg(test)]
use crate::rv64::verify::{verify_final_image, PublisherLayout};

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
        self.publisher().label()
    }

    const fn publisher(self) -> Publisher {
        match self {
            Self::Normal => Publisher::Normal,
            Self::Underflow => Publisher::Underflow,
            Self::Overflow => Publisher::Overflow,
            Self::OutOfGas => Publisher::OutOfGas,
            Self::Resource => Publisher::Resource,
            Self::Return => Publisher::Return,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct ExternalDeclaration {
    /// Word index relative to the owning fragment's entry symbol.
    pub(crate) site_word: u64,
    pub(crate) role: PublisherRole,
    pub(crate) kind: Transfer,
}

#[derive(Debug, Clone)]
pub(crate) struct LocalDeclaration {
    /// Word index relative to the owning fragment's entry symbol.
    pub(crate) site_word: u64,
    pub(crate) target_symbol: String,
    pub(crate) kind: Transfer,
}

/// Generated source and its transfer contract. The entry symbol is the
/// fragment's ownership key; generators use its deterministic occurrence index
/// for all local symbols.
/// `fixed_layout` feeds only the independent Phase 2.1 completeness check.
#[derive(Clone)]
pub(crate) struct SymbolicFragment {
    source: String,
    entry_symbol: String,
    external_references: Vec<ExternalDeclaration>,
    local_transfers: Vec<LocalDeclaration>,
    #[cfg(test)]
    fixed_layout: Fragment,
}

impl SymbolicFragment {
    pub(crate) fn new(
        source: String,
        entry_symbol: String,
        external_references: Vec<ExternalDeclaration>,
        local_transfers: Vec<LocalDeclaration>,
        _fixed_layout: Fragment,
    ) -> Self {
        Self {
            source,
            entry_symbol,
            external_references,
            local_transfers,
            #[cfg(test)]
            fixed_layout: _fixed_layout,
        }
    }
}

pub(crate) fn compile(bytecode: &[u8]) -> Result<CompiledRv64Program, CompileError> {
    compile_for_window(bytecode, UNASSIGNED_REGION.size())
}

pub(crate) fn compile_for_window(
    bytecode: &[u8],
    window_bytes: u64,
) -> Result<CompiledRv64Program, CompileError> {
    let window = EvmMemoryWindow::new(window_bytes)?;
    let instructions = decode_detailed(bytecode)?;
    let expected = instructions
        .iter()
        .map(|op| Fragment::from_decoded(op, bytecode))
        .collect::<Result<Vec<_>, _>>()
        .map_err(verification_error)?;
    let fragments = lower_decoded(bytecode, &instructions, window);
    compose_for_window(&fragments, expected.into_iter(), window)
}

#[cfg(test)]
fn lower(bytecode: &[u8]) -> Result<Vec<SymbolicFragment>, CompileError> {
    Ok(lower_decoded(
        bytecode,
        &decode_detailed(bytecode)?,
        EvmMemoryWindow::new(UNASSIGNED_REGION.size())?,
    ))
}

fn lower_decoded(
    bytecode: &[u8],
    instructions: &[DecodedInstruction],
    window: EvmMemoryWindow,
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
                DecodedInstruction::Return { .. } => generate_symbolic_return(index, window),
                DecodedInstruction::Mstore { .. } => {
                    generate_symbolic_mstore(index, continuation(), window)
                }
                DecodedInstruction::Mload { .. } => {
                    generate_symbolic_mload(index, continuation(), window)
                }
                DecodedInstruction::Gas { .. } => generate_symbolic_gas(index, continuation()),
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

fn stop_fragment() -> SymbolicFragment {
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

#[cfg(test)]
fn compose(fragments: &[SymbolicFragment]) -> Result<CompiledRv64Program, CompileError> {
    compose_for_window(
        fragments,
        fragments.iter().map(|fragment| fragment.fixed_layout),
        EvmMemoryWindow::new(UNASSIGNED_REGION.size())?,
    )
}

fn compose_for_window(
    fragments: &[SymbolicFragment],
    expected: impl Iterator<Item = Fragment> + Clone,
    window: EvmMemoryWindow,
) -> Result<CompiledRv64Program, CompileError> {
    let mut entries = HashSet::with_capacity(fragments.len());
    for fragment in fragments {
        if !entries.insert(fragment.entry_symbol.as_str()) {
            return Err(verification_error(format!(
                "duplicate fragment entry symbol {}",
                fragment.entry_symbol
            )));
        }
    }

    let publishers = publisher_inventory(fragments);
    let source = emit(fragments, &publishers);
    // Canonical source has one 32-bit instruction per nonempty, non-label line.
    // This includes the single-word aliases in the inline arithmetic leaves.
    let projected_len = source
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.ends_with(':'))
        .count()
        .checked_mul(RV64_INSTRUCTION_SIZE as usize)
        .ok_or_else(|| verification_error("projected image length overflow".to_owned()))?;
    validate_generated_code(ENTRY_PC, projected_len)?;

    let image = assemble_image(&source)?;
    let program = bind_program(fragments, &publishers, source, image, expected, window)?;
    if program.machine_code().len() != projected_len {
        return Err(verification_error(
            "assembled image length differs from canonical source projection".to_owned(),
        ));
    }
    Ok(program)
}

fn publisher_inventory(fragments: &[SymbolicFragment]) -> Vec<PublisherRole> {
    let mut roles = vec![PublisherRole::Normal];
    roles.extend(
        fragments
            .iter()
            .flat_map(|fragment| &fragment.external_references)
            .map(|declaration| declaration.role),
    );
    roles.sort_unstable();
    roles.dedup();
    roles
}

fn emit(fragments: &[SymbolicFragment], publishers: &[PublisherRole]) -> String {
    let mut source = String::new();
    for fragment in fragments {
        source.push_str(&fragment.source);
    }
    for role in publishers {
        source.push_str(&role.publisher().assembly());
    }
    source
}

fn assemble_image(source: &str) -> Result<AssemblyResult, CompileError> {
    let mut assembler = Assembler::new(Arch::Rv64);
    assembler
        .base_address(ENTRY_PC)
        .emit(source)
        .map_err(assembly_error)?;
    assembler.finish().map_err(assembly_error)
}

#[cfg(test)]
fn verified_program(
    fragments: &[SymbolicFragment],
    publishers: &[PublisherRole],
    assembly: String,
    image: AssemblyResult,
) -> Result<CompiledRv64Program, CompileError> {
    bind_program(
        fragments,
        publishers,
        assembly,
        image,
        fragments.iter().map(|fragment| fragment.fixed_layout),
        EvmMemoryWindow::new(UNASSIGNED_REGION.size())?,
    )
}

fn bind_program(
    fragments: &[SymbolicFragment],
    publishers: &[PublisherRole],
    assembly: String,
    image: AssemblyResult,
    expected: impl Iterator<Item = Fragment> + Clone,
    window: EvmMemoryWindow,
) -> Result<CompiledRv64Program, CompileError> {
    validate_generated_code(image.base_address(), image.len())?;
    let publisher_pcs = publishers
        .iter()
        .map(|role| {
            let label = role.label();
            image
                .label_address(label)
                .ok_or_else(|| verification_error(format!("missing publisher label {label}")))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let publisher_pc = |role: PublisherRole| {
        publishers
            .iter()
            .position(|candidate| *candidate == role)
            .map(|index| publisher_pcs[index])
            .ok_or_else(|| verification_error(format!("missing {role:?} publisher")))
    };

    let normal_pc = publisher_pc(PublisherRole::Normal)?;
    let mut fragment_end = normal_pc;
    let mut declarations = Vec::new();
    // Walk back from Normal so the next entry bounds each owner's sites.
    for fragment in fragments.iter().rev() {
        let entry_pc = image.label_address(&fragment.entry_symbol).ok_or_else(|| {
            verification_error(format!(
                "missing fragment entry label {}",
                fragment.entry_symbol
            ))
        })?;
        for declaration in &fragment.local_transfers {
            let target_pc = image
                .label_address(&declaration.target_symbol)
                .ok_or_else(|| {
                    verification_error(format!(
                        "missing local target label {}",
                        declaration.target_symbol
                    ))
                })?;
            declarations.push(DeclaredTransfer {
                site_pc: transfer_site_pc(entry_pc, fragment_end, declaration.site_word)?,
                target_pc,
                kind: declaration.kind,
            });
        }
        for declaration in &fragment.external_references {
            declarations.push(DeclaredTransfer {
                site_pc: transfer_site_pc(entry_pc, fragment_end, declaration.site_word)?,
                target_pc: publisher_pc(declaration.role)?,
                kind: declaration.kind,
            });
        }
        fragment_end = entry_pc;
    }

    verify_declared_transfers(image.bytes(), normal_pc, &declarations)
        .map_err(verification_error)?;
    let image = VerifiedImage::new(
        image.into_bytes(),
        expected,
        publisher_pcs,
        window.byte_len(),
    )
    .map_err(verification_error)?;
    let publisher_pcs = image.publisher_pcs();

    let end = ENTRY_PC
        .checked_add(image.bytes().len() as u64)
        .ok_or_else(|| verification_error("image end address overflow".to_owned()))?;
    let normal_index = publishers
        .iter()
        .position(|role| *role == PublisherRole::Normal)
        .expect("normal termination is always included");
    let normal_end = publisher_pcs.get(normal_index + 1).copied().unwrap_or(end);
    let mut exceptional_termination_instructions = 0u64;
    for (index, role) in publishers.iter().enumerate() {
        if matches!(
            role,
            PublisherRole::Normal | PublisherRole::Resource | PublisherRole::Return
        ) {
            continue;
        }
        let start = publisher_pcs[index];
        let next = publisher_pcs.get(index + 1).copied().unwrap_or(end);
        let words = next.checked_sub(start).ok_or_else(|| {
            verification_error(format!("{role:?} publisher precedes next publisher"))
        })? / RV64_INSTRUCTION_SIZE;
        exceptional_termination_instructions = exceptional_termination_instructions
            .checked_add(words)
            .ok_or_else(|| verification_error("exceptional publisher count overflow".to_owned()))?;
    }
    Ok(CompiledRv64Program {
        assembly,
        normal_termination_instructions: (normal_end - publisher_pcs[normal_index])
            / RV64_INSTRUCTION_SIZE,
        exceptional_termination_instructions,
        image,
    })
}

fn transfer_site_pc(entry_pc: u64, fragment_end: u64, site_word: u64) -> Result<u64, CompileError> {
    let pc = site_word
        .checked_mul(RV64_INSTRUCTION_SIZE)
        .and_then(|offset| entry_pc.checked_add(offset))
        .ok_or_else(|| verification_error("transfer site address overflow".to_owned()))?;
    if pc >= fragment_end {
        return Err(verification_error(format!(
            "transfer site {pc:#x} outside its owning fragment [{entry_pc:#x}, {fragment_end:#x})"
        )));
    }
    Ok(pc)
}

#[cfg(test)]
mod tests;
