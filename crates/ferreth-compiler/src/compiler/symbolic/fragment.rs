//! Symbolic source and the transfers declared by its emitter.

use crate::rv64::verify::{Fragment, Transfer};

use super::PublisherRole;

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
    pub(super) source: String,
    pub(super) entry_symbol: String,
    pub(super) external_references: Vec<ExternalDeclaration>,
    pub(super) local_transfers: Vec<LocalDeclaration>,
    #[cfg(test)]
    pub(super) fixed_layout: Fragment,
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
