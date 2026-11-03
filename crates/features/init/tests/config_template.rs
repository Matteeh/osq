//! Proves the committed `osq.toml` template parses to the defaults.

use osq_kernel_config::{Config, ExecutorConfig, Harness, PlannerConfig, parse_config};

/// The committed template `init` writes.
const TEMPLATE: &str = include_str!("../src/osq.toml");

/// Proves the template and its uncommented form both parse to the defaults.
///
/// Covers: rust-init/config-template-parses-to-the-defaults
#[test]
fn config_template_parses_to_the_defaults() {
    let expected = Config {
        max_concurrency: 1,
        executor: ExecutorConfig {
            harness: Harness::Pi,
            model: None,
        },
        planner: PlannerConfig {
            harness: Harness::Pi,
            model: None,
            agent: None,
        },
        ..Config::default()
    };
    assert_eq!(parse_config(TEMPLATE), Ok(expected.clone()));
    let joined = TEMPLATE
        .lines()
        .map(|line| line.strip_prefix("# ").unwrap_or(line))
        .collect::<Vec<_>>()
        .join("\n");
    let uncommented = format!("{joined}\n");
    assert_eq!(parse_config(&uncommented), Ok(expected));
}

/// Proves every template line is a setting, a commented setting or a note.
///
/// Covers: rust-init/config-template-parses-to-the-defaults
#[test]
fn config_template_lines_are_settings_or_notes() {
    for line in TEMPLATE.lines() {
        let note = line.is_empty() || line.starts_with("## ");
        let commented = line.starts_with("# ");
        let setting = matches!(
            line,
            "maxConcurrency = 1" | "[executor]" | "harness = \"pi\""
        );
        assert!(note || commented || setting, "{line:?}");
    }
}
