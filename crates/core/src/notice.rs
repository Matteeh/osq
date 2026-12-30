//! Notice limits: when a change's plan is worth a notice before its approval.
//!
//! Core names the limits; it never reads a proposal or config.

/// The limits that decide when a change's plan is worth a notice.
///
/// Implements: rust-core/notice-limits
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoticeLimits {
    /// How many notices lead.
    pub max_shown: usize,
    /// The most tasks a plan may hold without a notice.
    pub max_tasks: usize,
    /// The most existing files one task's scope may hold without a notice.
    pub max_resolved_files: usize,
    /// Scope patterns of the project's own rule files.
    pub rule_paths: Vec<String>,
}

impl Default for NoticeLimits {
    fn default() -> Self {
        Self {
            max_shown: 5,
            max_tasks: 6,
            max_resolved_files: 15,
            rule_paths: Vec::new(),
        }
    }
}
