//! Proves the committed template lists the server settings.

/// The committed template `init` writes.
const TEMPLATE: &str = include_str!("../src/osq.toml");

/// The note line the template carries about the server settings.
const NOTE: &str = "## [serve] is the server osq serve starts: its loopback port, the host names it answers to besides loopback, such as \"box.example.ts.net\", how many calls run at once, and how many milliseconds of file changes make one event for the browser.";

/// Proves the serve section lists the server settings after the retry table.
///
/// Covers: rust-init/config-template-lists-the-server
#[test]
fn config_template_lists_the_server() {
    let lines: Vec<&str> = TEMPLATE.lines().collect();
    let start = lines
        .iter()
        .position(|line| *line == "# [serve]")
        .expect("the template lists the serve table");
    let section: Vec<&str> = lines[start..]
        .iter()
        .copied()
        .take_while(|line| !line.is_empty())
        .collect();
    assert_eq!(
        section,
        [
            "# [serve]",
            "# port = 4173",
            "# allowedHosts = []",
            "# maxCalls = 8",
            "# eventDebounceMs = 100",
        ]
    );
    assert_eq!(lines[start - 1], NOTE);
    assert!(
        lines[start - 2].is_empty(),
        "a blank line precedes the note"
    );
    let retry = lines
        .iter()
        .position(|line| *line == "# [retry]")
        .expect("the template lists the retry table");
    assert!(start > retry, "the serve section follows the retry table");
}
