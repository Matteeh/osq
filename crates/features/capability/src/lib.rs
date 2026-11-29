//! The capability feature: renames or splits a capability into a change.
//!
//! This crate writes the same deltas, sidecars and proposal keys TypeScript's
//! `osq capability` writes. A feature crate depends only on core and kernel
//! crates, never on another feature (ADR 022).

mod arguments;
mod feature;
mod generate;
mod map;
mod naming;
mod proposal;

pub use feature::CapabilityFeature;
pub use map::{MoveTarget, read_move_map};
pub use naming::find_naming_files;
pub use proposal::{
    ProposalCreate, ProposalEdit, ProposalKind, edit_generated_proposal, read_generated_names,
};
