//! The plan feature: a planner writes a change folder.
//!
//! A feature crate depends only on kernel crates and core, never on another feature (ADR 022).

mod arguments;
mod feature;
mod files;
mod new;
mod next;
mod queue;
mod resume;
mod run;
mod steer;
mod trees;

pub use feature::PlanFeature;
