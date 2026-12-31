//! The export feature: writes everything osq knows about a project as plain files.
//!
//! A feature crate depends only on kernel crates and core, never on another
//! feature (ADR 022).

mod changes;
mod export;
mod feature;

pub use feature::ExportFeature;
