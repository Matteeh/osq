//! The show feature: prints one change's details as TypeScript's `osq show` does.
//!
//! A feature crate depends only on kernel crates and core, never on another feature (ADR 022).

mod actions;
mod archived;
mod clock;
mod digest;
mod document;
mod events;
mod facts;
mod feature;
mod graph;
mod header;
mod json;
mod lookup;
mod model;
mod planning;
mod runs;
mod runs_after;
mod source;
mod spec;
mod status;
mod tasks;
mod text;

pub use feature::ShowFeature;
