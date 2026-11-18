//! Scope globs and living capabilities' Code ownership (ADR 026).

pub(crate) mod glob;
pub(crate) mod ownership;
pub(crate) mod scope;

pub use glob::scope_covers_path;
pub use ownership::{CapabilityOwnership, owner_capabilities, read_capability_ownership};
pub use scope::scope_files;
