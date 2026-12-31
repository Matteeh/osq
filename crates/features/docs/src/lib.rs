//! The docs feature: one page per living capability and decision.
//!
//! A feature crate depends only on kernel crates and core, never on another
//! feature (ADR 022).

mod docs;
mod feature;
mod links;

pub use feature::DocsFeature;
