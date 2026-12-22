//! Bind resolved labels and declared transfers to an independently verified image.

use asm_rs::AssemblyResult;

use crate::{
    compiler::{verification_error, CompileError, CompiledRv64Program},
    rv64::{
        memory::{validate_generated_code, ENTRY_PC, RV64_INSTRUCTION_SIZE},
        verify::{verify_declared_transfers, DeclaredTransfer, VerifiedImage},
    },
};

use super::{PublisherRole, SymbolicFragment};

#[cfg(test)]
use crate::rv64::verify::Fragment;

pub(super) fn bind_program_for_bytecode(
    fragments: &[SymbolicFragment],
    publishers: &[PublisherRole],
    assembly: String,
    image: AssemblyResult,
    bytecode: &[u8],
) -> Result<CompiledRv64Program, CompileError> {
    bind_with_verifier(fragments, publishers, assembly, image, |bytes, pcs| {
        VerifiedImage::from_bytecode(bytes, bytecode, pcs)
    })
}

#[cfg(test)]
pub(super) fn bind_program(
    fragments: &[SymbolicFragment],
    publishers: &[PublisherRole],
    assembly: String,
    image: AssemblyResult,
    expected: impl Iterator<Item = Fragment> + Clone,
) -> Result<CompiledRv64Program, CompileError> {
    bind_with_verifier(fragments, publishers, assembly, image, |bytes, pcs| {
        VerifiedImage::new(bytes, expected, pcs)
    })
}

fn bind_with_verifier(
    fragments: &[SymbolicFragment],
    publishers: &[PublisherRole],
    assembly: String,
    image: AssemblyResult,
    verify: impl FnOnce(Vec<u8>, Vec<u64>) -> Result<VerifiedImage, String>,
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
    let image = verify(image.into_bytes(), publisher_pcs).map_err(verification_error)?;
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

pub(super) fn transfer_site_pc(
    entry_pc: u64,
    fragment_end: u64,
    site_word: u64,
) -> Result<u64, CompileError> {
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
