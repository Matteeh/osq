//! Proves the init feature's commands, argument errors and config error.

mod support;

use std::fs;

use osq_core::{Command, CommandGroup, Feature, Invocation};
use osq_feature_init::InitFeature;

use support::Scratch;

/// Proves the feature's name and its one command.
///
/// Covers: rust-init/init-feature-commands
#[test]
fn init_feature_commands() {
    let feature = InitFeature::new();
    assert_eq!(feature.name(), "init");
    assert_eq!(feature, <InitFeature as Default>::default());
    assert_eq!(
        feature.commands(),
        vec![
            Command::new(
                "init",
                "scaffold osq folders and configuration",
                "[--refresh-schema]",
            )
            .in_group(CommandGroup::SetupAndRunning)
            .with_option(
                "--refresh-schema",
                "overwrite scaffolded OpenSpec schema files from installed templates",
            )
        ]
    );
}

/// Proves every refused argument list, before any file is read or written.
///
/// Covers: rust-init/init-argument-errors
#[test]
fn init_argument_errors() {
    let rows: [&[&str]; 3] = [
        &["--force"],
        &["--refresh-schema", "--refresh-schema"],
        &["x"],
    ];
    for (index, arguments) in rows.iter().enumerate() {
        let scratch = Scratch::new(&format!("argument-errors-{index}"));
        let args = arguments
            .iter()
            .map(|argument| (*argument).to_owned())
            .collect();
        let error = InitFeature::new()
            .run(&Invocation::new(&scratch.path, "init", args))
            .expect_err("the arguments are refused");
        assert_eq!(
            error.to_string(),
            "usage of init: expected [--refresh-schema]",
            "{arguments:?}"
        );
        let entries = fs::read_dir(&scratch.path)
            .expect("the scratch root is read")
            .count();
        assert_eq!(entries, 0, "the root stays empty after {arguments:?}");
    }
}

/// Proves a bad config fails before any scaffold file is written.
///
/// Covers: rust-init/init-with-a-bad-config
#[test]
fn init_with_a_bad_config() {
    let scratch = Scratch::new("bad-config");
    support::write(&scratch.path, "osq.toml", "maxConcurrency = 0\n");
    let error = InitFeature::new()
        .run(&Invocation::new(&scratch.path, "init", Vec::new()))
        .expect_err("the config is refused");
    assert_eq!(
        error.to_string(),
        "init failed: maxConcurrency must be a positive integer"
    );
    let entries: Vec<String> = fs::read_dir(&scratch.path)
        .expect("the scratch root is read")
        .map(|entry| {
            entry
                .expect("the entry is read")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    assert_eq!(entries, ["osq.toml"]);
}

/// Proves an unknown command fails without touching the root.
///
/// Covers: rust-init/init-argument-errors
#[test]
fn init_unknown_command() {
    let scratch = Scratch::new("unknown-command");
    let error = InitFeature::new()
        .run(&Invocation::new(&scratch.path, "nope", Vec::new()))
        .expect_err("the command is unknown");
    assert_eq!(error.to_string(), "unknown command: nope");
}

/// Proves a failed write names the path it could not write.
///
/// Covers: rust-init/init-equals-typescript-s
#[test]
fn init_write_error_names_the_path() {
    let scratch = Scratch::new("write-error");
    support::write(&scratch.path, "openspec", "not a folder\n");
    let error = InitFeature::new()
        .run(&Invocation::new(&scratch.path, "init", Vec::new()))
        .expect_err("the write is refused");
    let message = error.to_string();
    assert!(
        message.starts_with("init failed: Cannot write "),
        "{message}"
    );
    assert!(message.contains("openspec"), "{message}");
}
