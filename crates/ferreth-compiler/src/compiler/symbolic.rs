//! Single-image composition for generated symbolic RV64 fragments.

use std::collections::HashSet;

use asm_rs::{Arch, Assembler, AssemblyResult};

use super::{assembly_error, verification_error, CompileError, CompiledRv64Program};

mod fragment;
mod lowering;

pub(crate) use super::publisher::PublisherRole;
pub(crate) use fragment::{ExternalDeclaration, LocalDeclaration, SymbolicFragment};
use lowering::lower_decoded;

use crate::{
    decode_detailed,
    rv64::{
        memory::{
            validate_generated_code, EvmMemoryWindow, ENTRY_PC, RV64_INSTRUCTION_SIZE,
            UNASSIGNED_REGION,
        },
        verify::{verify_declared_transfers, DeclaredTransfer, Fragment, VerifiedImage},
    },
};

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
        source.push_str(&role.assembly());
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
