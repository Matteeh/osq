//! Proves the committed template lists every gate key in reading order.

/// The committed template `init` writes.
const TEMPLATE: &str = include_str!("../src/osq.toml");

/// Proves the `[gates]` section lists the retry keys with their defaults.
///
/// Covers: rust-init/config-template-lists-the-gates
#[test]
fn config_template_lists_the_gates() {
    let lines: Vec<&str> = TEMPLATE
        .lines()
        .skip_while(|line| *line != "# [gates]")
        .take_while(|line| !line.is_empty())
        .collect();
    assert_eq!(
        lines,
        [
            "# [gates]",
            "# autoRetries = 1",
            "# commitRetries = 2",
            "# providerRetries = 3",
            "# providerRetryDelaySeconds = 300",
        ]
    );
}
