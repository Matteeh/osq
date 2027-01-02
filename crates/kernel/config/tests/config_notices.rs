//! Notice tests: the `[notices]` table and its keys.

use osq_core::NoticeLimits;
use osq_kernel_config::{ConfigError, parse_config};

/// A successful expected result with the given fields.
fn limits(
    max_shown: usize,
    max_tasks: usize,
    max_resolved_files: usize,
    rule_paths: &[&str],
) -> NoticeLimits {
    NoticeLimits {
        max_shown,
        max_tasks,
        max_resolved_files,
        rule_paths: rule_paths.iter().map(|path| (*path).to_owned()).collect(),
        ..NoticeLimits::default()
    }
}

/// The error a refused `notices` count gives.
fn bad_count(key: &str) -> Result<NoticeLimits, ConfigError> {
    Err(ConfigError::InvalidValue {
        key: key.to_owned(),
        reason: "must be a positive integer".to_owned(),
    })
}

/// The error a refused `notices.rulePaths` value gives.
fn bad_rule_paths() -> Result<NoticeLimits, ConfigError> {
    Err(ConfigError::InvalidValue {
        key: "notices.rulePaths".to_owned(),
        reason: "must be a list of scope patterns".to_owned(),
    })
}

/// Proves every row of the notice keys table.
///
/// Covers: rust-config/notice-keys
#[test]
fn notice_keys() {
    let rows: [(&str, Result<NoticeLimits, ConfigError>); 19] = [
        ("", Ok(limits(5, 6, 15, &[]))),
        ("[notices]", Ok(limits(5, 6, 15, &[]))),
        (
            "[notices]\nmaxShown = 1\nmaxTasks = 2\nmaxResolvedFiles = 3",
            Ok(limits(1, 2, 3, &[])),
        ),
        (
            "[notices]\nrulePaths = [\"docs/**\", \"a.md\"]",
            Ok(limits(5, 6, 15, &["docs/**", "a.md"])),
        ),
        (
            "[notices]\nquickTasks = 4\nquickRequirements = 5\nwideUses = 6",
            Ok(NoticeLimits {
                quick_tasks: 4,
                quick_requirements: 5,
                wide_uses: 6,
                ..limits(5, 6, 15, &[])
            }),
        ),
        ("[notices]\nquickTasks = 0", bad_count("notices.quickTasks")),
        (
            "[notices]\nquickRequirements = 0",
            bad_count("notices.quickRequirements"),
        ),
        ("[notices]\nwideUses = 0", bad_count("notices.wideUses")),
        ("[notices]\nmaxShown = 0", bad_count("notices.maxShown")),
        ("[notices]\nmaxTasks = 0", bad_count("notices.maxTasks")),
        (
            "[notices]\nmaxResolvedFiles = 0",
            bad_count("notices.maxResolvedFiles"),
        ),
        (
            "[notices]\nmaxTasks = 2.5",
            Err(ConfigError::WrongType {
                key: "notices.maxTasks".to_owned(),
                expected: "an integer",
            }),
        ),
        ("[notices]\nrulePaths = [\"a\", \" \"]", bad_rule_paths()),
        ("[notices]\nrulePaths = [1]", bad_rule_paths()),
        ("[notices]\nrulePaths = \"a\"", bad_rule_paths()),
        (
            "[notices]\nshown = 1",
            Err(ConfigError::UnknownKey {
                key: "notices.shown".to_owned(),
            }),
        ),
        (
            "[notices]\nshown = 1\nmaxShown = 0",
            Err(ConfigError::UnknownKey {
                key: "notices.shown".to_owned(),
            }),
        ),
        (
            "notices = true",
            Err(ConfigError::WrongType {
                key: "notices".to_owned(),
                expected: "a table",
            }),
        ),
        ("[notices]\nrulePaths = [\"\"]", bad_rule_paths()),
    ];
    for (text, expected) in rows {
        assert_eq!(
            parse_config(text).map(|config| config.notices),
            expected,
            "for {text:?}"
        );
    }
}
