//! Opencode argument and binary tests: every row of the two argument tables.

use std::collections::BTreeMap;

use osq_kernel_harnesses::{OpencodeSettings, opencode_args, resolve_opencode_binary};

/// The prompt every row passes as one argument.
const PROMPT: &str = "Do task 1.\nThen exit.";

/// The arguments every row starts with, before any model.
fn base() -> Vec<String> {
    [
        "run",
        PROMPT,
        "--standalone",
        "--agent",
        "osq-coder",
        "--auto",
        "--format",
        "json",
    ]
    .iter()
    .map(|argument| (*argument).to_owned())
    .collect()
}

/// One row of the "Arguments for opencode settings" table.
struct ArgsRow {
    /// The model, or none.
    model: Option<&'static str>,
    /// The variant, or none.
    variant: Option<&'static str>,
    /// The arguments after the base.
    after: &'static [&'static str],
}

/// Covers: rust-harnesses/arguments-for-opencode-settings
#[test]
fn arguments_for_opencode_settings() {
    let rows = [
        ArgsRow {
            model: None,
            variant: None,
            after: &[],
        },
        ArgsRow {
            model: None,
            variant: Some("high"),
            after: &[],
        },
        ArgsRow {
            model: Some("   "),
            variant: Some("high"),
            after: &[],
        },
        ArgsRow {
            model: Some(" opencode-go/deepseek-v4.1-flash "),
            variant: None,
            after: &["--model", "opencode-go/deepseek-v4.1-flash"],
        },
        ArgsRow {
            model: Some("opencode-go/deepseek-v4.1-flash"),
            variant: Some(" high "),
            after: &["--model", "opencode-go/deepseek-v4.1-flash#high"],
        },
        ArgsRow {
            model: Some("a/b"),
            variant: Some("  "),
            after: &["--model", "a/b"],
        },
        ArgsRow {
            model: Some("a/b#low"),
            variant: Some("high"),
            after: &["--model", "a/b#low"],
        },
    ];
    for (index, row) in rows.iter().enumerate() {
        let settings = OpencodeSettings {
            agent: "osq-coder".to_owned(),
            variant: row.variant.map(str::to_owned),
        };
        let expected: Vec<String> = base()
            .into_iter()
            .chain(row.after.iter().map(|argument| (*argument).to_owned()))
            .collect();
        assert_eq!(
            opencode_args(&settings, row.model, PROMPT),
            expected,
            "arguments row {} with model {:?} and variant {:?}",
            index + 1,
            row.model,
            row.variant
        );
    }
}

/// One row of the "Opencode binary order" table.
struct BinaryRow {
    /// The configured setting, or none.
    setting: Option<&'static str>,
    /// The `OPENCODE_PATH` value, or none when it is not set.
    env_path: Option<&'static str>,
    /// The program the row gives.
    program: &'static str,
}

/// Covers: rust-harnesses/opencode-binary-order
#[test]
fn opencode_binary_order() {
    let rows = [
        BinaryRow {
            setting: None,
            env_path: None,
            program: "opencode",
        },
        BinaryRow {
            setting: Some(" /opt/opencode "),
            env_path: None,
            program: "/opt/opencode",
        },
        BinaryRow {
            setting: Some("/opt/opencode"),
            env_path: Some(" /env/opencode "),
            program: "/env/opencode",
        },
        BinaryRow {
            setting: Some("/opt/opencode"),
            env_path: Some("  "),
            program: "/opt/opencode",
        },
        BinaryRow {
            setting: Some(" "),
            env_path: None,
            program: "opencode",
        },
    ];
    for (index, row) in rows.iter().enumerate() {
        let mut env = BTreeMap::new();
        if let Some(path) = row.env_path {
            env.insert("OPENCODE_PATH".to_owned(), path.to_owned());
        }
        assert_eq!(
            resolve_opencode_binary(row.setting, &env),
            row.program,
            "binary row {} with setting {:?} and OPENCODE_PATH {:?}",
            index + 1,
            row.setting,
            row.env_path
        );
    }
}
