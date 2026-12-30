//! Proves `--help --json` prints the CLI reference built from the features' data.

use std::path::Path;

use osq_cli::run_cli;
use osq_core::{Command, CommandGroup, Feature, FeatureError, Invocation, Output};
use serde_json::{Value, json};

/// A feature that lists fixed commands and runs none of them.
struct TestFeature {
    /// The feature's name.
    name: &'static str,
    /// The commands the feature lists.
    commands: Vec<Command>,
}

impl Feature for TestFeature {
    /// The feature's name.
    fn name(&self) -> &str {
        self.name
    }

    /// The commands the feature lists.
    fn commands(&self) -> Vec<Command> {
        self.commands.clone()
    }

    /// Returns no output; the reference never runs a command.
    fn run(&self, _invocation: &Invocation) -> Result<Output, FeatureError> {
        Ok(Output::text(""))
    }
}

/// The two features the scenario names.
fn two_features() -> Vec<Box<dyn Feature>> {
    vec![
        Box::new(TestFeature {
            name: "alpha",
            commands: vec![
                Command::new("one", "does one", "<id> [--json]")
                    .in_group(CommandGroup::Everyday)
                    .with_argument("<id>", "the change")
                    .with_option("--json", "print JSON"),
            ],
        }),
        Box::new(TestFeature {
            name: "beta",
            commands: vec![Command::new("two", "does two", "")],
        }),
    ]
}

/// The document the scenario expects.
fn expected() -> Value {
    json!({
        "version": env!("CARGO_PKG_VERSION"),
        "commands": [
            {
                "name": "one",
                "summary": "does one",
                "usage": "<id> [--json]",
                "group": "Everyday",
                "arguments": [{"name": "<id>", "description": "the change"}],
                "options": [{"term": "--json", "description": "print JSON"}],
            },
            {
                "name": "two",
                "summary": "does two",
                "usage": "",
                "group": "Other",
                "arguments": [],
                "options": [],
            },
        ],
    })
}

/// Proves every arguments row of "Reference JSON from the features' data".
///
/// Covers: rust-cli/reference-json-from-the-features-data
#[test]
fn reference_json_from_the_features_data() {
    let registry = two_features();
    for arguments in [["--help", "--json"], ["-h", "--json"], ["help", "--json"]] {
        let args: Vec<String> = arguments.iter().map(|value| (*value).to_owned()).collect();
        let result = run_cli(&registry, Path::new("/project"), &args);
        assert_eq!(result.code, 0, "{arguments:?}");
        assert_eq!(result.stderr, "", "{arguments:?}");
        assert!(result.stdout.ends_with('\n'), "{arguments:?}");
        assert_eq!(
            result.stdout.matches('\n').count(),
            1,
            "one JSON object and one newline for {arguments:?}"
        );
        let actual: Value =
            serde_json::from_str(&result.stdout).expect("stdout is one JSON document");
        assert_eq!(actual, expected(), "{arguments:?}");
    }

    let extra = run_cli(
        &registry,
        Path::new("/project"),
        &["--help", "--json", "x"]
            .iter()
            .map(|value| (*value).to_owned())
            .collect::<Vec<String>>(),
    );
    assert_eq!(extra.code, 0);
    assert_eq!(extra.stderr, "");
    assert!(
        extra.stdout.starts_with("Usage: osq <command> [args]\n"),
        "a longer help list keeps the text help"
    );

    let command = run_cli(
        &registry,
        Path::new("/project"),
        &["one", "--json"]
            .iter()
            .map(|value| (*value).to_owned())
            .collect::<Vec<String>>(),
    );
    assert_eq!(command.code, 0);
    assert_eq!(command.stderr, "");
    assert_eq!(command.stdout, "", "a command's --json still dispatches");
}
