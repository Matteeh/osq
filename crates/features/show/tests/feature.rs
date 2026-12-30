//! Proves the show feature's name, command and refusal.

use std::fs;
use std::path::{Path, PathBuf};

use osq_core::{Access, Command, CommandGroup, CommandTool, Feature, FeatureError, Invocation};
use osq_feature_show::ShowFeature;

/// Creates an empty scratch project root for one test.
fn scratch(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("the scratch root is created");
    root
}

/// Proves the feature's name, its three commands and its refusal of another command.
///
/// Covers: rust-show/show-feature-commands
#[test]
fn show_feature_commands() {
    let feature = ShowFeature;
    assert_eq!(feature.name(), "show");
    assert_eq!(
        feature.commands(),
        [
            Command::new(
                "show",
                "show detailed change information, tasks, and event timeline",
                "[--json] <id>",
            )
            .in_group(CommandGroup::Inspection)
            .with_argument("<id>", "the change's id or full folder name")
            .with_option("--json", "print change details and digest as JSON")
            .with_access(Access::Read),
            Command::new(
                "spec",
                "list living capabilities and their requirements, or print one requirement",
                "[capability] [requirement]",
            )
            .in_group(CommandGroup::Inspection)
            .with_argument("[capability]", "the capability's name")
            .with_argument("[requirement]", "the requirement's name")
            .with_access(Access::Read)
            .as_tool(
                CommandTool::new(
                    "List living capabilities and requirements, or print one requirement",
                )
                .with_optional_input("capability", "the capability's name")
                .with_optional_input("requirement", "the requirement's name"),
            ),
            Command::new(
                "status",
                "show status overview of change folders and tasks",
                "",
            )
            .in_group(CommandGroup::Inspection)
            .with_access(Access::Read),
        ]
    );
    let root = scratch("show-feature-commands");
    let error = feature
        .run(&Invocation::new(&root, "inbox", Vec::new()))
        .expect_err("the feature refuses another command");
    assert_eq!(error.to_string(), "unknown command: inbox");
    assert!(matches!(error, FeatureError::UnknownCommand { .. }));
}
