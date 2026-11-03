//! Turning an agent's exit, findings and overrides into a gate verdict.
//!
//! Implements: rust-agents/gate-verdict

use std::collections::HashSet;

use crate::findings::{Finding, FindingsError, Severity};
use crate::overrides::Override;

/// How a gate agent stopped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GateExit {
    /// The agent finished and wrote its findings.
    Finished,
    /// The agent crashed with a process exit code.
    Crashed(i32),
    /// The agent ran past its time limit.
    TimedOut,
}

/// What a gate decided.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// The gate passed.
    Pass {
        /// Findings below the blocking severity, in file order.
        warnings: Vec<Finding>,
        /// Findings an override names, in file order.
        overridden: Vec<Finding>,
    },
    /// The gate blocked.
    Block {
        /// Findings at the blocking severity, in file order.
        blocking: Vec<Finding>,
        /// Findings an override names, in file order.
        overridden: Vec<Finding>,
        /// Why the gate blocked without findings, such as a crash.
        reason: Option<String>,
    },
}

/// Decides a gate from its exit, findings, overrides and blocking severity.
///
/// `blocking` is the lowest severity that blocks. An unanchored finding counts
/// as a warning, and an overridden finding never blocks.
///
/// Implements: rust-agents/gate-verdict
#[must_use]
pub fn gate_verdict(
    exit: GateExit,
    findings: Result<Vec<Finding>, FindingsError>,
    overrides: &[Override],
    blocking: Severity,
) -> Verdict {
    match exit {
        GateExit::Finished => {}
        GateExit::Crashed(code) => {
            return block_reason(format!("agent exited {code}"));
        }
        GateExit::TimedOut => return block_reason("agent timed out".to_owned()),
    }
    let findings = match findings {
        Ok(findings) => findings,
        Err(error) => return block_reason(format!("findings unreadable: {error}")),
    };
    decide(findings, overrides, blocking)
}

/// Decides a finished gate from readable findings.
///
/// Implements: rust-agents/gate-verdict
fn decide(findings: Vec<Finding>, overrides: &[Override], blocking: Severity) -> Verdict {
    let overridden_ids: HashSet<&str> =
        overrides.iter().map(|over| over.finding.as_str()).collect();
    let mut blocking_findings = Vec::new();
    let mut warnings = Vec::new();
    let mut overridden = Vec::new();
    for finding in findings {
        if overridden_ids.contains(finding.id.as_str()) {
            overridden.push(finding);
        } else if blocks(effective_severity(&finding), blocking) {
            blocking_findings.push(finding);
        } else {
            warnings.push(finding);
        }
    }
    if blocking_findings.is_empty() {
        Verdict::Pass {
            warnings,
            overridden,
        }
    } else {
        Verdict::Block {
            blocking: blocking_findings,
            overridden,
            reason: None,
        }
    }
}

/// Builds a block that a reason decides rather than findings.
///
/// Implements: rust-agents/gate-verdict
fn block_reason(reason: String) -> Verdict {
    Verdict::Block {
        blocking: Vec::new(),
        overridden: Vec::new(),
        reason: Some(reason),
    }
}

/// A finding's severity, with an unanchored finding counted as a warning.
///
/// Implements: rust-agents/gate-verdict
fn effective_severity(finding: &Finding) -> Severity {
    if finding.anchor.is_none() {
        Severity::Warning
    } else {
        finding.severity
    }
}

/// Whether a severity is at or above the lowest severity that blocks.
///
/// Implements: rust-agents/gate-verdict
fn blocks(severity: Severity, blocking: Severity) -> bool {
    rank(severity) <= rank(blocking)
}

/// Orders severities from the strictest to the least strict.
///
/// Implements: rust-agents/gate-verdict
fn rank(severity: Severity) -> u8 {
    match severity {
        Severity::Error => 0,
        Severity::Warning => 1,
    }
}
