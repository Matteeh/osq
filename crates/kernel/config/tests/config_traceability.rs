//! Traceability tests: every row of "Traceability values", the defaults, the
//! scope text and the errors.

use osq_kernel_config::{
    Config, ConfigError, MutationConfig, TraceabilityCapabilities, TraceabilityConfig,
    TraceabilityMode, parse_config,
};

/// The `TraceabilityConfig` whose every field is its default.
fn defaults() -> TraceabilityConfig {
    TraceabilityConfig {
        capabilities: TraceabilityCapabilities::Named(Vec::new()),
        mode: TraceabilityMode::Warn,
        focused_tests: None,
        mutation: None,
    }
}

/// A named capability list in file order.
fn named(names: &[&str]) -> TraceabilityCapabilities {
    TraceabilityCapabilities::Named(names.iter().map(|name| (*name).to_owned()).collect())
}

/// A mutation table with its command and budget.
fn mutation(command: &str, budget_seconds: u64) -> MutationConfig {
    MutationConfig {
        command: command.to_owned(),
        budget_seconds,
    }
}

/// Proves every valid row of the "Traceability values" table and its scope.
///
/// Covers: rust-config/traceability-values
#[test]
fn traceability_values() {
    let rows = [
        ("", defaults(), None),
        (
            "[traceability]\ncapabilities = \"all\"",
            TraceabilityConfig {
                capabilities: TraceabilityCapabilities::All,
                ..defaults()
            },
            Some("every capability"),
        ),
        (
            "[traceability]\ncapabilities = [\"alpha\", \"beta\"]\nmode = \"require\"",
            TraceabilityConfig {
                capabilities: named(&["alpha", "beta"]),
                mode: TraceabilityMode::Require,
                ..defaults()
            },
            Some("alpha, beta"),
        ),
        (
            "[traceability]\nfocusedTests = \"node --test {files}\"",
            TraceabilityConfig {
                focused_tests: Some("node --test {files}".to_owned()),
                ..defaults()
            },
            None,
        ),
        (
            "[traceability.mutation]\ncommand = \"stryker run\"",
            TraceabilityConfig {
                mutation: Some(mutation("stryker run", 300)),
                ..defaults()
            },
            None,
        ),
        (
            "[traceability.mutation]\ncommand = \"stryker run\"\nbudgetSeconds = 60",
            TraceabilityConfig {
                mutation: Some(mutation("stryker run", 60)),
                ..defaults()
            },
            None,
        ),
    ];
    for (text, expected, scope) in rows {
        let config = parse_config(text).expect("the text is valid");
        assert_eq!(config.traceability, expected, "for {text:?}");
        assert_eq!(
            config.traceability.scope().as_deref(),
            scope,
            "for {text:?}"
        );
    }
}

/// Proves every error row of the "Traceability values" table.
///
/// Covers: rust-config/traceability-values
#[test]
fn traceability_errors() {
    let rows = [
        (
            "[traceability]\ncapabilities = \"some\"",
            ConfigError::InvalidValue {
                key: "traceability.capabilities".to_owned(),
                reason: "must be \"all\" or a list of capability names".to_owned(),
            },
        ),
        (
            "[traceability]\ncapabilities = [1]",
            ConfigError::InvalidValue {
                key: "traceability.capabilities".to_owned(),
                reason: "must be \"all\" or a list of capability names".to_owned(),
            },
        ),
        (
            "[traceability]\nmode = \"strict\"",
            ConfigError::InvalidValue {
                key: "traceability.mode".to_owned(),
                reason: "must be one of: warn, require".to_owned(),
            },
        ),
        (
            "[traceability]\nfocusedTests = \"node --test\"",
            ConfigError::InvalidValue {
                key: "traceability.focusedTests".to_owned(),
                reason: "must be a command containing {files}".to_owned(),
            },
        ),
        (
            "[traceability]\nfocusedTests = 3",
            ConfigError::WrongType {
                key: "traceability.focusedTests".to_owned(),
                expected: "a string",
            },
        ),
        (
            "[traceability.mutation]\nbudgetSeconds = 60",
            ConfigError::InvalidValue {
                key: "traceability.mutation.command".to_owned(),
                reason: "is required".to_owned(),
            },
        ),
        (
            "[traceability.mutation]\ncommand = \"s\"\nbudgetSeconds = 0",
            ConfigError::InvalidValue {
                key: "traceability.mutation.budgetSeconds".to_owned(),
                reason: "must be a positive integer".to_owned(),
            },
        ),
        (
            "traceability = 1",
            ConfigError::WrongType {
                key: "traceability".to_owned(),
                expected: "a table",
            },
        ),
        (
            "[traceability]\ncoverage = true",
            ConfigError::UnknownKey {
                key: "traceability.coverage".to_owned(),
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

/// Proves the defaults, the scope of an empty list and the partial tables.
///
/// Covers: rust-config/traceability-values
#[test]
fn traceability_defaults_and_partial_tables() {
    assert_eq!(TraceabilityConfig::default(), defaults());
    assert_eq!(TraceabilityCapabilities::default(), named(&[]));
    assert_eq!(TraceabilityMode::default(), TraceabilityMode::Warn);
    assert_eq!(TraceabilityConfig::default().scope(), None);
    assert_eq!(
        parse_config("").expect("empty text is valid").traceability,
        defaults()
    );
    assert_eq!(Config::default().traceability, defaults());
    let rows = [
        ("[traceability]", defaults()),
        ("[traceability]\ncapabilities = []", defaults()),
        ("[traceability]\nmode = \"warn\"", defaults()),
        (
            "[traceability]\nmode = \"require\"",
            TraceabilityConfig {
                mode: TraceabilityMode::Require,
                ..defaults()
            },
        ),
        (
            "[traceability]\ncapabilities = [\"alpha\"]",
            TraceabilityConfig {
                capabilities: named(&["alpha"]),
                ..defaults()
            },
        ),
        (
            "maxConcurrency = 4\n[traceability]\ncapabilities = \"all\"",
            TraceabilityConfig {
                capabilities: TraceabilityCapabilities::All,
                ..defaults()
            },
        ),
    ];
    for (text, expected) in rows {
        assert_eq!(
            parse_config(text).expect("the text is valid").traceability,
            expected,
            "for {text:?}"
        );
    }
}

/// Proves the remaining shape errors of the traceability values.
///
/// Covers: rust-config/traceability-values
#[test]
fn traceability_more_errors() {
    let rows = [
        (
            "[traceability]\ncapabilities = 1",
            ConfigError::InvalidValue {
                key: "traceability.capabilities".to_owned(),
                reason: "must be \"all\" or a list of capability names".to_owned(),
            },
        ),
        (
            "[traceability]\ncapabilities = [\"alpha\", 1]",
            ConfigError::InvalidValue {
                key: "traceability.capabilities".to_owned(),
                reason: "must be \"all\" or a list of capability names".to_owned(),
            },
        ),
        (
            "[traceability]\nmode = 1",
            ConfigError::InvalidValue {
                key: "traceability.mode".to_owned(),
                reason: "must be one of: warn, require".to_owned(),
            },
        ),
        (
            "[traceability]\nfocusedTests = \"\"",
            ConfigError::InvalidValue {
                key: "traceability.focusedTests".to_owned(),
                reason: "must be a command containing {files}".to_owned(),
            },
        ),
        (
            "[traceability]\nmutation = 1",
            ConfigError::WrongType {
                key: "traceability.mutation".to_owned(),
                expected: "a table",
            },
        ),
        (
            "[traceability.mutation]\ncommand = \"\"",
            ConfigError::InvalidValue {
                key: "traceability.mutation.command".to_owned(),
                reason: "must be a non-empty string".to_owned(),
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

/// Proves the mutation errors and the reading order of the keys.
///
/// Covers: rust-config/traceability-values
#[test]
fn traceability_order_and_mutation_errors() {
    let rows = [
        (
            "[traceability.mutation]\ncommand = \"s\"\nbudgetSeconds = -1",
            ConfigError::InvalidValue {
                key: "traceability.mutation.budgetSeconds".to_owned(),
                reason: "must be a positive integer".to_owned(),
            },
        ),
        (
            "[traceability.mutation]\ncommand = \"s\"\nbudgetSeconds = 1.5",
            ConfigError::WrongType {
                key: "traceability.mutation.budgetSeconds".to_owned(),
                expected: "an integer",
            },
        ),
        (
            "[traceability.mutation]\ncoverage = true",
            ConfigError::UnknownKey {
                key: "traceability.mutation.coverage".to_owned(),
            },
        ),
        (
            "[traceability]\nmode = \"strict\"\ncapabilities = \"some\"",
            ConfigError::InvalidValue {
                key: "traceability.capabilities".to_owned(),
                reason: "must be \"all\" or a list of capability names".to_owned(),
            },
        ),
        (
            "[traceability]\ncoverage = true\ncapabilities = \"some\"",
            ConfigError::UnknownKey {
                key: "traceability.coverage".to_owned(),
            },
        ),
        (
            "[traceability.mutation]\ncommand = \"s\"\nbudgetSeconds = 0\ncoverage = true",
            ConfigError::UnknownKey {
                key: "traceability.mutation.coverage".to_owned(),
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

/// Proves a valid focused command and a trimmed mutation command are kept.
///
/// Covers: rust-config/traceability-values
#[test]
fn traceability_kept_values() {
    let config = parse_config(
        "[traceability]\nfocusedTests = \"{files}\"\n\
         [traceability.mutation]\ncommand = \"  stryker run  \"",
    )
    .expect("the text is valid");
    assert_eq!(
        config.traceability.focused_tests.as_deref(),
        Some("{files}")
    );
    assert_eq!(
        config.traceability.mutation,
        Some(mutation("stryker run", 300))
    );
}
