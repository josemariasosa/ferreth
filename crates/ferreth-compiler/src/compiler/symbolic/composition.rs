//! Compose ordered fragments and publishers, then assemble one RV64 image.

use std::collections::HashSet;

use asm_rs::{Arch, Assembler, AssemblyResult};

use crate::{
    compiler::{assembly_error, verification_error, CompileError, CompiledRv64Program},
    rv64::{
        memory::{validate_generated_code, EvmMemoryWindow, ENTRY_PC, RV64_INSTRUCTION_SIZE},
        verify::Fragment,
    },
};

use super::{binding::bind_program, PublisherRole, SymbolicFragment};

pub(super) fn compose_for_window(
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

pub(super) fn publisher_inventory(fragments: &[SymbolicFragment]) -> Vec<PublisherRole> {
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

pub(super) fn emit(fragments: &[SymbolicFragment], publishers: &[PublisherRole]) -> String {
    let mut source = String::new();
    for fragment in fragments {
        source.push_str(&fragment.source);
    }
    for role in publishers {
        source.push_str(&role.assembly());
    }
    source
}

pub(super) fn assemble_image(source: &str) -> Result<AssemblyResult, CompileError> {
    let mut assembler = Assembler::new(Arch::Rv64);
    assembler
        .base_address(ENTRY_PC)
        .emit(source)
        .map_err(assembly_error)?;
    assembler.finish().map_err(assembly_error)
}
