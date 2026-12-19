//! Single-image compilation of generated symbolic RV64 fragments.

use super::{verification_error, CompileError, CompiledRv64Program};

mod binding;
mod composition;
mod fragment;
mod lowering;

pub(crate) use super::publisher::PublisherRole;
use composition::compose_for_window;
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
#[cfg(test)]
use binding::bind_program;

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
