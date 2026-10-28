//! Proves the lint feature's name and one command.

use osq_core::{Command, CommandGroup, Feature};
use osq_feature_lint::LintFeature;

/// Proves "Lint feature commands".
///
/// Covers: rust-lint/lint-feature-commands
#[test]
fn lint_feature_commands() {
    let feature = LintFeature;
    assert_eq!(feature.name(), "lint");
    assert_eq!(
        feature.commands(),
        vec![
            Command::new(
                "lint",
                "validate a change's delta specs and the Rust link gates",
                "[--json] [--repository] [ids...]",
            )
            .in_group(CommandGroup::Plumbing)
            .with_argument("[ids...]", "the change ids to lint")
            .with_option("--json", "print findings as JSON")
            .with_option("--repository", "list every repository finding")
        ]
    );
}
