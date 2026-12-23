//! Retry tests: the `[retry]` table and its `fromDeadPatch` key.

use osq_kernel_config::{ConfigError, RetryConfig, parse_config};

/// Proves every row of the retry keys table.
///
/// Covers: rust-config/retry-keys
#[test]
fn retry_keys() {
    let rows: [(&str, Result<RetryConfig, ConfigError>); 7] = [
        (
            "",
            Ok(RetryConfig {
                from_dead_patch: false,
            }),
        ),
        (
            "[retry]",
            Ok(RetryConfig {
                from_dead_patch: false,
            }),
        ),
        (
            "[retry]\nfromDeadPatch = true",
            Ok(RetryConfig {
                from_dead_patch: true,
            }),
        ),
        (
            "[retry]\nfromDeadPatch = false",
            Ok(RetryConfig {
                from_dead_patch: false,
            }),
        ),
        (
            "[retry]\nfromDeadPatch = \"yes\"",
            Err(ConfigError::WrongType {
                key: "retry.fromDeadPatch".to_owned(),
                expected: "a boolean",
            }),
        ),
        (
            "[retry]\nfromPatch = true",
            Err(ConfigError::UnknownKey {
                key: "retry.fromPatch".to_owned(),
            }),
        ),
        (
            "retry = true",
            Err(ConfigError::WrongType {
                key: "retry".to_owned(),
                expected: "a table",
            }),
        ),
    ];
    for (text, expected) in rows {
        assert_eq!(
            parse_config(text).map(|config| config.retry),
            expected,
            "for {text:?}"
        );
    }
}
