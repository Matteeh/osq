//! Proves the capability feature's command data and its argument refusals.

use std::fs;
use std::path::{Path, PathBuf};

use osq_core::{Command, CommandGroup, Feature, FeatureError, Invocation};
use osq_feature_capability::CapabilityFeature;

/// The expected usage the feature refuses with.
const EXPECTED: &str =
    "expected rename <old> <new> --change <id> | split <old> --map <file> --change <id>";

/// A fresh empty root under `CARGO_TARGET_TMPDIR`, named after its test.
fn empty_root(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("capability_feature")
        .join(name)
        .join("root");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("the root is created");
    root
}

/// Proves "Capability feature commands".
///
/// Covers: rust-capability/capability-feature-commands
#[test]
fn commands_are_the_feature_contract() {
    let feature = CapabilityFeature::new();
    assert_eq!(feature.name(), "capability");
    let expected = Command::new(
        "capability",
        "generate the deltas that rename or split a capability into a change",
        "rename <old> <new> --change <id> | split <old> --map <file> --change <id>",
    )
    .in_group(CommandGroup::Plumbing)
    .with_argument("<old>", "the capability to take requirements from")
    .with_argument(
        "<new>",
        "the capability a rename moves every requirement to",
    )
    .with_option("--change <id>", "unapproved change folder to write into")
    .with_option("--map <file>", "YAML map of target capabilities");
    assert_eq!(feature.commands(), vec![expected]);
}

/// Proves every row of "Capability argument errors".
///
/// Covers: rust-capability/capability-argument-errors
#[test]
fn argument_errors() {
    let rows: [&[&str]; 10] = [
        &[],
        &["rename", "a"],
        &["rename", "a", "b"],
        &["rename", "a", "b", "--change"],
        &["rename", "a", "b", "--change", "1", "--change", "2"],
        &["rename", "a", "b", "--map", "m.yml", "--change", "1"],
        &["rename", "a", "--change", "1", "--extra"],
        &["split", "a", "--change", "1"],
        &["split", "a", "b", "--map", "m.yml", "--change", "1"],
        &["move", "a", "b", "--change", "1"],
    ];
    for (index, row) in rows.iter().enumerate() {
        let root = empty_root(&format!("row_{index}"));
        let feature = CapabilityFeature::new();
        let args: Vec<String> = row.iter().map(|argument| (*argument).to_string()).collect();
        let error = feature
            .run(&Invocation::new(&root, "capability", args))
            .expect_err("the arguments are refused");
        assert!(
            matches!(
                error,
                FeatureError::Usage {
                    ref command,
                    ref message,
                    ..
                } if command == "capability" && message == EXPECTED
            ),
            "row {index} gave {error}"
        );
        assert!(
            fs::read_dir(&root)
                .expect("the root reads")
                .next()
                .is_none(),
            "row {index} wrote into the root"
        );
    }
}

/// Proves a command other than `capability` is unknown.
///
/// Covers: rust-capability/capability-feature-commands
#[test]
fn other_commands_are_unknown() {
    let root = empty_root("unknown_command");
    let error = CapabilityFeature::new()
        .run(&Invocation::new(&root, "other", Vec::new()))
        .expect_err("another command is unknown");
    assert_eq!(error, FeatureError::unknown_command("other"));
}
