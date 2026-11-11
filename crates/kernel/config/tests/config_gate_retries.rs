//! Retry gate tests: every row of "Retry gate values".

use std::time::Duration;

use osq_kernel_config::{ConfigError, parse_config};

/// Proves the value rows of the "Retry gate values" table.
///
/// Covers: rust-config/retry-gate-values
#[test]
fn retry_gate_values() {
    let readings = [
        ("", (1, 3, 300)),
        ("[gates]", (1, 3, 300)),
        (
            "[gates]\nautoRetries = 0\nproviderRetries = 0\nproviderRetryDelaySeconds = 0",
            (0, 0, 0),
        ),
        ("[gates]\nautoRetries = 4", (4, 3, 300)),
        ("[gates]\nproviderRetries = 5", (1, 5, 300)),
        ("[gates]\nproviderRetryDelaySeconds = 120", (1, 3, 120)),
    ];
    for (text, (auto_retries, provider_retries, delay_seconds)) in readings {
        let config = parse_config(text).expect("the text is valid");
        assert_eq!(config.gates.auto_retries, auto_retries, "for {text:?}");
        assert_eq!(
            config.gates.provider_retries, provider_retries,
            "for {text:?}"
        );
        assert_eq!(
            config.gates.provider_retry_delay,
            Duration::from_secs(delay_seconds),
            "for {text:?}"
        );
        assert_eq!(config.gates.commit_retries, 2, "for {text:?}");
    }
}

/// Proves the error rows of the "Retry gate values" table.
///
/// Covers: rust-config/retry-gate-values
#[test]
fn retry_gate_errors() {
    let errors = [
        (
            "[gates]\nautoRetries = -1",
            ConfigError::InvalidValue {
                key: "gates.autoRetries".to_owned(),
                reason: "must be a non-negative integer".to_owned(),
            },
        ),
        (
            "[gates]\nproviderRetries = -1",
            ConfigError::InvalidValue {
                key: "gates.providerRetries".to_owned(),
                reason: "must be a non-negative integer".to_owned(),
            },
        ),
        (
            "[gates]\nproviderRetryDelaySeconds = -1",
            ConfigError::InvalidValue {
                key: "gates.providerRetryDelaySeconds".to_owned(),
                reason: "must be a non-negative integer".to_owned(),
            },
        ),
        (
            "[gates]\nautoRetries = \"1\"",
            ConfigError::WrongType {
                key: "gates.autoRetries".to_owned(),
                expected: "an integer",
            },
        ),
        (
            "[gates]\nproviderRetries = 1.5",
            ConfigError::WrongType {
                key: "gates.providerRetries".to_owned(),
                expected: "an integer",
            },
        ),
        (
            "[gates]\nproviderRetryDelaySeconds = \"300\"",
            ConfigError::WrongType {
                key: "gates.providerRetryDelaySeconds".to_owned(),
                expected: "an integer",
            },
        ),
        (
            "[gates]\nproviderRetryDelaySeconds = \"x\"\ncommitRetries = -1\nautoRetries = \"x\"",
            ConfigError::WrongType {
                key: "gates.autoRetries".to_owned(),
                expected: "an integer",
            },
        ),
        (
            "[gates]\nproviderRetryDelaySeconds = \"x\"\nproviderRetries = -1\ncommitRetries = -1",
            ConfigError::InvalidValue {
                key: "gates.commitRetries".to_owned(),
                reason: "must be a non-negative integer".to_owned(),
            },
        ),
        (
            "[gates]\nproviderRetryDelaySeconds = \"x\"\nproviderRetries = -1",
            ConfigError::InvalidValue {
                key: "gates.providerRetries".to_owned(),
                reason: "must be a non-negative integer".to_owned(),
            },
        ),
    ];
    for (text, expected) in errors {
        assert_eq!(
            parse_config(text).expect_err("the text must fail"),
            expected,
            "for {text:?}"
        );
    }
}
