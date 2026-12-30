//! Proves the default notice limits.

use osq_core::NoticeLimits;

/// Proves `NoticeLimits::default()` holds the notice defaults.
///
/// Covers: rust-core/default-notice-limits
#[test]
fn default_notice_limits() {
    assert_eq!(
        NoticeLimits::default(),
        NoticeLimits {
            max_shown: 5,
            max_tasks: 6,
            max_resolved_files: 15,
            rule_paths: Vec::new(),
        }
    );
}
