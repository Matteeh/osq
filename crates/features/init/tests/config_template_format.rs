//! Proves the committed template notes the format commands.

/// The committed template `init` writes.
const TEMPLATE: &str = include_str!("../src/osq.toml");

/// The note line the template carries about each language's format command.
const NOTE: &str = "## [format] sets each language's format command, which osq runs on a task's changed files of that language before its verify, such as rust = \"rustfmt --edition 2024 {files}\"; none is set by default.";

/// Proves exactly one `## [format]` note exists and follows the autopilot block.
///
/// Covers: rust-init/config-template-notes-the-format-commands
#[test]
fn config_template_notes_the_format_commands() {
    let lines: Vec<&str> = TEMPLATE.lines().collect();
    let notes: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| line.starts_with("## [format]"))
        .map(|(index, _)| index)
        .collect();
    assert_eq!(notes.len(), 1, "exactly one line starts with ## [format]");
    let note = notes[0];
    assert_eq!(lines[note], NOTE);
    let autopilot = lines
        .iter()
        .position(|line| *line == "# maxPlanners = 1")
        .expect("the autopilot block lists maxPlanners");
    assert!(note > autopilot, "the note follows the autopilot block");
}
