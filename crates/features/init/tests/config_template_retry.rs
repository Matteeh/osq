//! Proves the committed template lists the retry setting.

/// The committed template `init` writes.
const TEMPLATE: &str = include_str!("../src/osq.toml");

/// The note line the template carries about the retry setting.
const NOTE: &str = "## [retry] fromDeadPatch lets a retry of a task that died only on its scope or test gate start from that attempt's saved patch, without the paths that broke the gate.";

/// Proves the retry section lists `fromDeadPatch` after the format note.
///
/// Covers: rust-init/config-template-lists-the-retry-setting
#[test]
fn config_template_lists_the_retry_setting() {
    let lines: Vec<&str> = TEMPLATE.lines().collect();
    let start = lines
        .iter()
        .position(|line| *line == "# [retry]")
        .expect("the template lists the retry table");
    let section: Vec<&str> = lines[start..]
        .iter()
        .copied()
        .take_while(|line| !line.is_empty())
        .collect();
    assert_eq!(section, ["# [retry]", "# fromDeadPatch = false"]);
    assert_eq!(lines[start - 1], NOTE);
    let format = lines
        .iter()
        .position(|line| line.starts_with("## [format]"))
        .expect("the template notes the format commands");
    assert!(start > format, "the retry section follows the format note");
}
