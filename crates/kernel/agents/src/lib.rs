//! Agents adapter: reads the agent folders, each with a skill file, a config and an output contract.
//!
//! A kernel crate depends only on core and other kernel crates (ADR 022).

mod findings;
mod overrides;
mod verdict;

pub use findings::{Anchor, Finding, FindingsError, Severity, parse_findings};
pub use overrides::{Override, read_overrides};
pub use verdict::{GateExit, Verdict, gate_verdict};
