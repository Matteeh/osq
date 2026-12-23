//! Proves the committed template lists every autopilot key in reading order.

/// The committed template `init` writes.
const TEMPLATE: &str = include_str!("../src/osq.toml");

/// Proves the `[autopilot]` section lists its keys with their defaults.
///
/// Covers: rust-init/config-template-lists-autopilot
#[test]
fn config_template_lists_autopilot() {
    let lines: Vec<&str> = TEMPLATE
        .lines()
        .skip_while(|line| *line != "# [autopilot]")
        .take_while(|line| !line.is_empty())
        .collect();
    assert_eq!(
        lines,
        ["# [autopilot]", "# enabled = false", "# maxPlanners = 1"]
    );
}
