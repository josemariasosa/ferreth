//! Single-image compilation of generated symbolic RV64 fragments.

use super::{verification_error, CompileError, CompiledRv64Program};

mod binding;
mod composition;
mod fragment;
mod lowering;

pub(crate) use super::publisher::PublisherRole;
#[cfg(test)]
use binding::bind_program;
use binding::bind_program_for_bytecode;
use composition::{compose_image, ComposedImage};
pub(crate) use fragment::{ExternalDeclaration, LocalDeclaration, SymbolicFragment};
use lowering::lower_decoded;

use crate::decode_detailed;
#[cfg(test)]
use crate::rv64::verify::Fragment;

#[cfg(test)]
use asm_rs::AssemblyResult;

pub(crate) fn compile(bytecode: &[u8]) -> Result<CompiledRv64Program, CompileError> {
    let instructions = decode_detailed(bytecode)?;
    let fragments = lower_decoded(bytecode, &instructions);
    compose_verified_for_bytecode(&fragments, bytecode)
}

fn compose_verified_for_bytecode(
    fragments: &[SymbolicFragment],
    bytecode: &[u8],
) -> Result<CompiledRv64Program, CompileError> {
    compose_with_binding(fragments, |publishers, assembly, image| {
        bind_program_for_bytecode(fragments, publishers, assembly, image, bytecode)
    })
}

fn compose_with_binding(
    fragments: &[SymbolicFragment],
    bind: impl FnOnce(
        &[PublisherRole],
        String,
        asm_rs::AssemblyResult,
    ) -> Result<CompiledRv64Program, CompileError>,
) -> Result<CompiledRv64Program, CompileError> {
    let ComposedImage {
        publishers,
        assembly,
        image,
        projected_len,
    } = compose_image(fragments)?;
    let program = bind(&publishers, assembly, image)?;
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
    Ok(lower_decoded(bytecode, &decode_detailed(bytecode)?))
}

#[cfg(test)]
fn compose(fragments: &[SymbolicFragment]) -> Result<CompiledRv64Program, CompileError> {
    compose_with_binding(fragments, |publishers, assembly, image| {
        verified_program(fragments, publishers, assembly, image)
    })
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
    )
}

#[cfg(test)]
mod tests;
