//! Single-image compilation of generated symbolic RV64 fragments.

use super::{verification_error, CompileError, CompiledRv64Program};

mod binding;
mod composition;
mod fragment;
mod lowering;

pub(crate) use super::publisher::PublisherRole;
use binding::bind_program;
use composition::{compose_image, ComposedImage};
pub(crate) use fragment::{ExternalDeclaration, LocalDeclaration, SymbolicFragment};
use lowering::lower_decoded;

use crate::{
    decode_detailed,
    rv64::{
        memory::{EvmMemoryWindow, UNASSIGNED_REGION},
        verify::Fragment,
    },
};

#[cfg(test)]
use asm_rs::AssemblyResult;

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

fn compose_for_window(
    fragments: &[SymbolicFragment],
    expected: impl Iterator<Item = Fragment> + Clone,
    window: EvmMemoryWindow,
) -> Result<CompiledRv64Program, CompileError> {
    let ComposedImage {
        publishers,
        assembly,
        image,
        projected_len,
    } = compose_image(fragments)?;
    let program = bind_program(fragments, &publishers, assembly, image, expected, window)?;
    // Preserve binding errors ahead of any source-projection mismatch.
    if program.machine_code().len() != projected_len {
        return Err(verification_error(
            "assembled image length differs from canonical source projection".to_owned(),
        ));
    }
    Ok(program)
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

#[cfg(test)]
mod tests;
