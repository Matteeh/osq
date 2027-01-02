//! Autopilot tests: the `[autopilot]` table, its defaults and what blocks
//! autopilot from planning.

use osq_kernel_config::{AutopilotConfig, ConfigError, autopilot_blocker, parse_config};

/// Proves the autopilot defaults and every value the table accepts.
///
/// Covers: rust-config/autopilot-keys
#[test]
fn autopilot_keys() {
    assert_eq!(
        AutopilotConfig::default(),
        AutopilotConfig {
            enabled: false,
            max_planners: 1,
        }
    );
    let rows = [
        ("", false, 1),
        ("[autopilot]", false, 1),
        ("[autopilot]\nenabled = true", true, 1),
        ("[autopilot]\nenabled = true\nmaxPlanners = 3", true, 3),
    ];
    for (text, enabled, max_planners) in rows {
        let config = parse_config(text).expect("the text is valid");
        assert_eq!(
            (config.autopilot.enabled, config.autopilot.max_planners),
            (enabled, max_planners),
            "for {text:?}"
        );
    }
}

/// Proves every wrong type, unknown key and refused value row.
///
/// Covers: rust-config/autopilot-keys
#[test]
fn autopilot_key_errors() {
    let rows: [(&str, ConfigError); 7] = [
        (
            "[autopilot]\nenabled = \"yes\"",
            ConfigError::WrongType {
                key: "autopilot.enabled".to_owned(),
                expected: "a boolean",
            },
        ),
        (
            "[autopilot]\nmaxPlanners = 0",
            ConfigError::InvalidValue {
                key: "autopilot.maxPlanners".to_owned(),
                reason: "must be a positive integer".to_owned(),
            },
        ),
        (
            "[autopilot]\nmaxPlanners = -2",
            ConfigError::InvalidValue {
                key: "autopilot.maxPlanners".to_owned(),
                reason: "must be a positive integer".to_owned(),
            },
        ),
        (
            "[autopilot]\nmaxPlanners = \"2\"",
            ConfigError::WrongType {
                key: "autopilot.maxPlanners".to_owned(),
                expected: "an integer",
            },
        ),
        (
            "[autopilot]\nplanner = \"pi\"",
            ConfigError::UnknownKey {
                key: "autopilot.planner".to_owned(),
            },
        ),
        (
            "autopilot = true",
            ConfigError::WrongType {
                key: "autopilot".to_owned(),
                expected: "a table",
            },
        ),
        (
            "[autopilot]\nmaxPlanners = 4294967296",
            ConfigError::InvalidValue {
                key: "autopilot.maxPlanners".to_owned(),
                reason: "must be a positive integer".to_owned(),
            },
        ),
    ];
    for (text, expected) in rows {
        assert_eq!(
            parse_config(text).map(|config| config.autopilot),
            Err(expected),
            "for {text:?}"
        );
    }
}

/// Proves every row of the autopilot blocker table.
///
/// Covers: rust-config/autopilot-blockers
#[test]
fn autopilot_blockers() {
    let rows: [(&str, Option<&str>); 6] = [
        (
            "",
            Some("osq.toml names no planner; add a [planner] table with harness and model"),
        ),
        (
            "[executor]\nharness = \"pi\"\nmodel = \"m\"\n[vcs]\nenabled = true\nauthor = \"osq <osq@example.com>\"",
            Some("osq.toml names no planner; add a [planner] table with harness and model"),
        ),
        (
            "[planner]\nharness = \"codex\"\nmodel = \"m\"\n[vcs]\nenabled = true\nauthor = \"osq <osq@example.com>\"",
            Some("osq cannot start the [planner] harness codex; name pi, opencode or claude"),
        ),
        (
            "[planner]\nharness = \"pi\"\nmodel = \"m\"",
            Some("vcs.enabled is off; autopilot plans in git worktrees"),
        ),
        (
            "[planner]\nharness = \"pi\"\nmodel = \"m\"\n[vcs]\nenabled = true\nauthor = \"osq <osq@example.com>\"",
            None,
        ),
        (
            "[autopilot]\nenabled = true\n[planner]\nharness = \"pi\"\nmodel = \"m\"\n[vcs]\nenabled = true\nauthor = \"osq <osq@example.com>\"",
            None,
        ),
    ];
    for (text, expected) in rows {
        let config = parse_config(text).expect("the text is valid");
        assert_eq!(
            autopilot_blocker(&config).as_deref(),
            expected,
            "for {text:?}"
        );
    }
}
