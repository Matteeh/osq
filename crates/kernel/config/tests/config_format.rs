//! Format tests: each language's command, its trimming and every error row.

use osq_core::Language;
use osq_kernel_config::{Config, ConfigError, FormatConfig, parse_config};

/// The four format commands of a config, in `Language::ALL` order.
fn commands(config: &Config) -> [Option<&str>; 4] {
    [
        config.format.command(Language::TypeScript),
        config.format.command(Language::Rust),
        config.format.command(Language::Python),
        config.format.command(Language::Go),
    ]
}

/// Proves each row of the format commands table.
///
/// Covers: rust-config/format-commands
#[test]
fn format_commands() {
    assert_eq!(
        Config::default().format,
        FormatConfig::default(),
        "an absent table is the default"
    );
    let rows: [(&str, [Option<&str>; 4]); 5] = [
        ("", [None, None, None, None]),
        ("[format]", [None, None, None, None]),
        (
            "[format]\nrust = \"rustfmt --edition 2024 {files}\"",
            [None, Some("rustfmt --edition 2024 {files}"), None, None],
        ),
        (
            "[format]\ntypescript = \"  biome format --write {files}  \"\ngo = \"gofmt -w {files}\"",
            [
                Some("biome format --write {files}"),
                None,
                None,
                Some("gofmt -w {files}"),
            ],
        ),
        (
            "[format]\npython = \"ruff format {files}\"",
            [None, None, Some("ruff format {files}"), None],
        ),
    ];
    for (text, expected) in rows {
        let config = parse_config(text).expect("the text is valid");
        assert_eq!(commands(&config), expected, "for {text:?}");
    }
}

/// Proves every error row of the format commands table.
///
/// Covers: rust-config/format-commands
#[test]
fn format_command_errors() {
    let rows = [
        (
            "[format]\nrust = \"cargo fmt\"",
            ConfigError::InvalidValue {
                key: "format.rust".to_owned(),
                reason: "must be a command containing {files}".to_owned(),
            },
        ),
        (
            "[format]\nrust = 1",
            ConfigError::WrongType {
                key: "format.rust".to_owned(),
                expected: "a string",
            },
        ),
        (
            "[format]\njava = \"x {files}\"",
            ConfigError::UnknownKey {
                key: "format.java".to_owned(),
            },
        ),
        (
            "format = \"x {files}\"",
            ConfigError::WrongType {
                key: "format".to_owned(),
                expected: "a table",
            },
        ),
    ];
    for (text, expected) in rows {
        assert_eq!(
            parse_config(text).expect_err("the text must fail"),
            expected,
            "for {text:?}"
        );
    }
}
