//! The report feature: displays the read model through report, query and the dashboard.
//!
//! A feature crate depends only on kernel crates and core, never on another feature (ADR 022).

mod feature;
mod query;
mod report;
mod steps;

pub use feature::ReportFeature;
