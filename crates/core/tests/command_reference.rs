//! Proves a command's reference data: its builders, defaults and group titles.

use osq_core::{Command, CommandGroup};

/// Proves every THEN line of "Command builders".
///
/// Covers: rust-core/command-builders
#[test]
fn command_builders() {
    let command = Command::new("say", "Says words", "<words>... [--loud]")
        .in_group(CommandGroup::Inspection)
        .with_argument("<words>...", "the words to say")
        .with_option("--loud", "say them loudly")
        .with_option("-q, --quiet", "say them softly");

    assert_eq!(command.group, CommandGroup::Inspection);

    assert_eq!(command.arguments.len(), 1, "{:?}", command.arguments);
    let argument = &command.arguments[0];
    assert_eq!(argument.name, "<words>...");
    assert_eq!(argument.description, "the words to say");

    let terms: Vec<&str> = command
        .options
        .iter()
        .map(|option| option.term.as_str())
        .collect();
    assert_eq!(terms, ["--loud", "-q, --quiet"]);
    let descriptions: Vec<&str> = command
        .options
        .iter()
        .map(|option| option.description.as_str())
        .collect();
    assert_eq!(descriptions, ["say them loudly", "say them softly"]);
}

/// Proves "Command without reference data".
///
/// Covers: rust-core/command-without-reference-data
#[test]
fn command_without_reference_data() {
    let command = Command::new("say", "Says words", "<words>...");

    assert_eq!(command.group, CommandGroup::Other);
    assert!(command.arguments.is_empty(), "{:?}", command.arguments);
    assert!(command.options.is_empty(), "{:?}", command.options);
}

/// Proves every THEN line of "Group titles".
///
/// Covers: rust-core/group-titles
#[test]
fn group_titles() {
    let groups = [
        CommandGroup::Everyday,
        CommandGroup::SetupAndRunning,
        CommandGroup::Inspection,
        CommandGroup::Plumbing,
        CommandGroup::Other,
    ];
    let titles: Vec<&str> = groups.iter().map(|group| group.title()).collect();
    assert_eq!(
        titles,
        [
            "Everyday",
            "Setup and running",
            "Inspection",
            "Plumbing",
            "Other"
        ]
    );
}
