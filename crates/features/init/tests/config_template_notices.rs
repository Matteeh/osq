//! Proves the committed template lists the notice settings.

/// The committed template `init` writes.
const TEMPLATE: &str = include_str!("../src/osq.toml");

/// The note line the template carries about the notice settings.
const NOTE: &str = "## [notices] says when osq approve and the change page point at a plan before you approve it: how many notices lead, how many tasks or files are many, what a plan that needs only a quick look may hold, how many parts make a part widely used, and which paths besides osq's own rule files hold rules.";

/// Proves the notice section lists the notice settings after the serve table.
///
/// Covers: rust-init/config-template-lists-the-notices
#[test]
fn config_template_lists_the_notices() {
    let lines: Vec<&str> = TEMPLATE.lines().collect();
    let start = lines
        .iter()
        .position(|line| *line == "# [notices]")
        .expect("the template lists the notices table");
    let section: Vec<&str> = lines[start..]
        .iter()
        .copied()
        .take_while(|line| !line.is_empty())
        .collect();
    assert_eq!(
        section,
        [
            "# [notices]",
            "# maxShown = 5",
            "# maxTasks = 6",
            "# maxResolvedFiles = 15",
            "# quickTasks = 2",
            "# quickRequirements = 3",
            "# wideUses = 10",
            "# rulePaths = []",
        ]
    );
    assert_eq!(lines[start - 1], NOTE);
    assert!(
        lines[start - 2].is_empty(),
        "a blank line precedes the note"
    );
    assert_eq!(
        start + section.len(),
        lines.len(),
        "the notice section ends the file"
    );
    let serve = lines
        .iter()
        .position(|line| *line == "# [serve]")
        .expect("the template lists the serve table");
    assert!(start > serve, "the notice section follows the serve table");
}
