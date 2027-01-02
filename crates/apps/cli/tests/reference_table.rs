//! Proves the registered commands' reference data and each listed option's acceptance.

use std::fs;
use std::path::Path;

use osq_cli::{features, run_cli};
use osq_core::{Command, CommandGroup};

/// One row of the reference table: a command's name, group, arguments and options.
struct Row {
    /// The command's name, as the CLI spells it.
    name: &'static str,
    /// The help group the command sits in.
    group: CommandGroup,
    /// The argument names, as their usages write them.
    arguments: &'static [&'static str],
    /// The option terms, with short forms and values.
    options: &'static [&'static str],
}

/// The reference table of every registered command, in registry and command order.
const TABLE: [Row; 27] = [
    Row {
        name: "queue",
        group: CommandGroup::Plumbing,
        arguments: &[],
        options: &[],
    },
    Row {
        name: "plan",
        group: CommandGroup::Everyday,
        arguments: &["<id>", "<name>"],
        options: &[
            "--next [<slug>]",
            "--replan",
            "-p, --print",
            "--brief <file>",
        ],
    },
    Row {
        name: "approve",
        group: CommandGroup::Everyday,
        arguments: &["<id>"],
        options: &["--base-ok", "--ignore-dirty"],
    },
    Row {
        name: "reject",
        group: CommandGroup::Everyday,
        arguments: &["<id>"],
        options: &["--reason <text>"],
    },
    Row {
        name: "run",
        group: CommandGroup::Plumbing,
        arguments: &["<id>", "<task>"],
        options: &[],
    },
    Row {
        name: "archive",
        group: CommandGroup::Plumbing,
        arguments: &["<change>"],
        options: &[],
    },
    Row {
        name: "land",
        group: CommandGroup::Everyday,
        arguments: &["<id>"],
        options: &[],
    },
    Row {
        name: "sync",
        group: CommandGroup::Plumbing,
        arguments: &["<id>"],
        options: &[],
    },
    Row {
        name: "message",
        group: CommandGroup::Plumbing,
        arguments: &["<id>"],
        options: &[],
    },
    Row {
        name: "inbox",
        group: CommandGroup::Everyday,
        arguments: &[],
        options: &["--json"],
    },
    Row {
        name: "report",
        group: CommandGroup::Inspection,
        arguments: &[],
        options: &["--json"],
    },
    Row {
        name: "query",
        group: CommandGroup::Inspection,
        arguments: &["[select]"],
        options: &["--json"],
    },
    Row {
        name: "show",
        group: CommandGroup::Inspection,
        arguments: &["<id>"],
        options: &["--json"],
    },
    Row {
        name: "spec",
        group: CommandGroup::Inspection,
        arguments: &["[capability]", "[requirement]"],
        options: &[],
    },
    Row {
        name: "status",
        group: CommandGroup::Inspection,
        arguments: &[],
        options: &[],
    },
    Row {
        name: "lint",
        group: CommandGroup::Plumbing,
        arguments: &["[ids...]"],
        options: &["--json", "--repository"],
    },
    Row {
        name: "doctor",
        group: CommandGroup::Inspection,
        arguments: &[],
        options: &[],
    },
    Row {
        name: "retry",
        group: CommandGroup::Everyday,
        arguments: &["<id>", "<task|change>"],
        options: &[],
    },
    Row {
        name: "manual",
        group: CommandGroup::Everyday,
        arguments: &["<comment>", "[paths...]"],
        options: &[],
    },
    Row {
        name: "init",
        group: CommandGroup::SetupAndRunning,
        arguments: &[],
        options: &["--refresh-schema"],
    },
    Row {
        name: "watch",
        group: CommandGroup::SetupAndRunning,
        arguments: &[],
        options: &["--background", "--stop"],
    },
    Row {
        name: "server",
        group: CommandGroup::SetupAndRunning,
        arguments: &["start", "stop"],
        options: &[],
    },
    Row {
        name: "serve",
        group: CommandGroup::SetupAndRunning,
        arguments: &[],
        options: &["--port <port>"],
    },
    Row {
        name: "mcp",
        group: CommandGroup::SetupAndRunning,
        arguments: &[],
        options: &["--cwd <dir>"],
    },
    Row {
        name: "capability",
        group: CommandGroup::Plumbing,
        arguments: &["<old>", "<new>"],
        options: &["--change <id>", "--map <file>"],
    },
    Row {
        name: "export",
        group: CommandGroup::SetupAndRunning,
        arguments: &["<folder>"],
        options: &[],
    },
    Row {
        name: "import",
        group: CommandGroup::SetupAndRunning,
        arguments: &[],
        options: &[],
    },
];

/// The arguments of every accepted-option run, one row each.
const ACCEPTED: [&[&str]; 21] = [
    &["plan", "--next"],
    &["plan", "--next", "x", "--replan"],
    &["plan", "1", "--print"],
    &["plan", "1", "-p"],
    &["plan", "x", "--brief", "b.md"],
    &["approve", "1", "--base-ok"],
    &["approve", "1", "--ignore-dirty"],
    &["reject", "1", "--reason", "why"],
    &["inbox", "--json"],
    &["report", "--json"],
    &["query", "--json", "SELECT 1"],
    &["show", "--json", "1"],
    &["lint", "--json"],
    &["lint", "--repository"],
    &["init", "--refresh-schema"],
    &["watch", "--background"],
    &["watch", "--stop"],
    &["serve", "--port", "0"],
    &["mcp", "--cwd", "."],
    &["capability", "rename", "a", "b", "--change", "1"],
    &[
        "capability",
        "split",
        "a",
        "--map",
        "m.yml",
        "--change",
        "1",
    ],
];

/// The distinct words in `text` that start with `--`, sorted.
fn long_words(text: &str) -> Vec<String> {
    let bytes = text.as_bytes();
    let mut words = Vec::new();
    let mut index = 0;
    while index + 1 < bytes.len() {
        if bytes[index] == b'-' && bytes[index + 1] == b'-' {
            let start = index;
            index += 2;
            while index < bytes.len() && matches!(bytes[index], b'a'..=b'z' | b'0'..=b'9' | b'-') {
                index += 1;
            }
            words.push(text[start..index].to_owned());
        } else {
            index += 1;
        }
    }
    words.sort();
    words.dedup();
    words
}

/// The short and long forms in an option term, such as `-p` and `--print`.
fn option_words(term: &str) -> Vec<String> {
    term.split(|character: char| character == ',' || character.is_whitespace())
        .filter(|word| word.starts_with('-'))
        .map(ToOwned::to_owned)
        .collect()
}

/// Proves the reference table of every command the features list.
///
/// Covers: rust-cli/reference-data-of-every-command
#[test]
fn reference_data_of_every_command() {
    let commands: Vec<Command> = features()
        .iter()
        .flat_map(|feature| feature.commands())
        .collect();
    assert_eq!(commands.len(), TABLE.len(), "one row for each command");
    for (command, row) in commands.iter().zip(&TABLE) {
        assert_eq!(command.name, row.name, "command order");
        assert_eq!(command.group, row.group, "{} group", row.name);
        let arguments: Vec<&str> = command
            .arguments
            .iter()
            .map(|argument| argument.name.as_str())
            .collect();
        assert_eq!(arguments, row.arguments, "{} arguments", row.name);
        let options: Vec<&str> = command
            .options
            .iter()
            .map(|option| option.term.as_str())
            .collect();
        assert_eq!(options, row.options, "{} options", row.name);
        for argument in &command.arguments {
            assert!(
                !argument.description.trim().is_empty(),
                "{} argument {} has a description",
                row.name,
                argument.name
            );
            assert!(
                command.usage.contains(&argument.name),
                "{} argument {} appears in usage {:?}",
                row.name,
                argument.name,
                command.usage
            );
        }
        for option in &command.options {
            assert!(
                !option.description.trim().is_empty(),
                "{} option {} has a description",
                row.name,
                option.term
            );
        }
        let usage_words = long_words(&command.usage);
        let mut term_words: Vec<String> = command
            .options
            .iter()
            .flat_map(|option| long_words(&option.term))
            .collect();
        term_words.sort();
        term_words.dedup();
        assert_eq!(
            term_words, usage_words,
            "{} option words against usage {:?}",
            row.name, command.usage
        );
    }
}

/// Proves each accepted-option row runs without a usage error on a fresh empty root.
///
/// Covers: rust-cli/every-listed-option-is-accepted
#[test]
fn every_listed_option_is_accepted() {
    let registry = features();
    let base = Path::new(env!("CARGO_TARGET_TMPDIR")).join("reference-table-accepted");
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).expect("the scratch base is created");
    let mut rows: Vec<Vec<String>> = Vec::new();
    for (index, arguments) in ACCEPTED.iter().enumerate() {
        let root = base.join(index.to_string());
        fs::create_dir_all(&root).expect("the scratch root is created");
        let args: Vec<String> = arguments.iter().map(|value| (*value).to_owned()).collect();
        let result = run_cli(&registry, &root, &args);
        assert!(
            !result.stderr.starts_with("usage of "),
            "{arguments:?}: {}",
            result.stderr
        );
        rows.push(args);
    }
    for command in registry.iter().flat_map(|feature| feature.commands()) {
        for option in &command.options {
            for word in option_words(&option.term) {
                assert!(
                    rows.iter().flatten().any(|argument| *argument == word),
                    "{} option {} word {} is not named by a row",
                    command.name,
                    option.term,
                    word
                );
            }
        }
    }
}
