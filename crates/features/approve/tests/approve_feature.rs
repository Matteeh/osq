//! Proves the approve feature's commands and its argument errors.

mod support;

use osq_core::{Access, Command, CommandGroup, Feature, FeatureError};
use osq_feature_approve::ApproveFeature;

use support::{run_args, scratch};

/// Proves the feature's name and its commands.
///
/// Covers: rust-approve/approve-feature-commands
#[test]
fn approve_feature_commands() {
    let feature = ApproveFeature;
    assert_eq!(feature.name(), "approve");

    let commands = feature.commands();
    assert_eq!(commands.len(), 2, "two commands");
    assert_eq!(
        commands[0],
        Command::new(
            "approve",
            "lint, hash, and approve change folders",
            "<id> [--base-ok] [--ignore-dirty]"
        )
        .in_group(CommandGroup::Everyday)
        .with_argument("<id>", "the change's id or full folder name")
        .with_option(
            "--base-ok",
            "approve even when HEAD is not the default branch"
        )
        .with_option(
            "--ignore-dirty",
            "approve despite uncommitted changes in task scope",
        )
        .with_access(Access::Human),
        "the approve command"
    );
    assert_eq!(
        commands[1],
        Command::new(
            "reject",
            "move an eligible active change intact into rejected history",
            "<id> --reason <text>"
        )
        .in_group(CommandGroup::Everyday)
        .with_argument("<id>", "the change's id or full folder name")
        .with_option("--reason <text>", "reason for rejecting the change")
        .with_access(Access::Human),
        "the reject command"
    );
}

/// Proves every row of "Approve argument errors".
///
/// Covers: rust-approve/approve-argument-errors
#[test]
fn approve_argument_errors() {
    let root = scratch("argument_errors");
    let cases: Vec<(&str, &str, Vec<&str>, &str)> = vec![
        (
            "no args",
            "approve",
            vec![],
            "usage of approve: expected one change id, got 0",
        ),
        (
            "two args",
            "approve",
            vec!["1", "2"],
            "usage of approve: expected one change id, got 2",
        ),
        (
            "unknown command",
            "queue",
            vec!["1"],
            "unknown command: queue",
        ),
        (
            "only flags",
            "approve",
            vec!["--base-ok", "--ignore-dirty"],
            "usage of approve: expected one change id, got 0",
        ),
        (
            "flags around two ids",
            "approve",
            vec!["1", "--base-ok", "2"],
            "usage of approve: expected one change id, got 2",
        ),
    ];
    for (name, command, args, expected) in cases {
        let result = run_args(&root, command, &args);
        let error = result.expect_err("the invocation fails");
        assert_eq!(error.to_string(), expected, "{name}");
        match &error {
            FeatureError::Usage { command, .. } => assert_eq!(command, "approve", "{name}"),
            FeatureError::UnknownCommand { .. } => {}
            other => panic!("{name}: expected a usage or unknown command error, got {other:?}"),
        }
    }
    let error = run_args(
        &root,
        "approve",
        &["--ignore-dirty", "9", "--base-ok", "--base-ok"],
    )
    .expect_err("an unknown change is refused");
    assert_eq!(
        error.to_string(),
        "approve failed: no change matches \"9\"; give the change's number, such as 7 or 007, or its full folder name",
        "flags leave one change id"
    );
    match error {
        FeatureError::Failed { command, .. } => assert_eq!(command, "approve", "failed command"),
        other => panic!("expected a failed error, got {other:?}"),
    }
}
