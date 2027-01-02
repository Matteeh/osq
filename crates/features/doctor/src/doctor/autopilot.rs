//! Doctor's autopilot check line.
//!
//! The line is pure text over the loaded config (ADR 023).

use osq_kernel_config::{Config, autopilot_blocker};

/// Builds doctor's `autopilot` line when the loaded config turns autopilot on.
///
/// Implements: rust-doctor/doctor-autopilot-check
pub(super) fn autopilot_line(config: &Config) -> Option<String> {
    if !config.autopilot.enabled {
        return None;
    }
    Some(match autopilot_blocker(config) {
        Some(reason) => format!("[fail] autopilot: {reason}"),
        None => format!(
            "[ok] autopilot: on, planner {} {}, at most {} planners at once",
            config.planner.harness.as_str(),
            config.planner.model.as_deref().unwrap_or_default(),
            config.autopilot.max_planners
        ),
    })
}
