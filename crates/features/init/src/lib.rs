//! The init feature: scaffolds a project as TypeScript's `osq init` does.
//!
//! A feature crate depends only on kernel crates and core, never on another
//! feature (ADR 022). The managed blocks are core's one copy.

mod feature;
mod files;
mod init;
mod managed;
mod opencode;
mod result;
mod scaffold;
mod templates;

pub use feature::InitFeature;
