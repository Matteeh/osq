//! Watch tests: the poll default and every `[watch]` result and error.

use std::time::Duration;

use osq_kernel_config::{ConfigError, WatchConfig, parse_config};

/// Proves every watch poll row: the default, a value and every error.
///
/// Covers: rust-config/watch-poll
#[test]
fn watch_poll() {
    let rows: [(&str, Result<Duration, ConfigError>); 7] = [
        ("", Ok(Duration::from_secs(30))),
        ("[watch]", Ok(Duration::from_secs(30))),
        ("[watch]\npollSeconds = 5", Ok(Duration::from_secs(5))),
        (
            "[watch]\npollSeconds = 0",
            Err(ConfigError::InvalidValue {
                key: "watch.pollSeconds".to_owned(),
                reason: "must be a positive integer".to_owned(),
            }),
        ),
        (
            "[watch]\npollSeconds = \"5\"",
            Err(ConfigError::WrongType {
                key: "watch.pollSeconds".to_owned(),
                expected: "an integer",
            }),
        ),
        (
            "[watch]\npoll = 5",
            Err(ConfigError::UnknownKey {
                key: "watch.poll".to_owned(),
            }),
        ),
        (
            "watch = 5",
            Err(ConfigError::WrongType {
                key: "watch".to_owned(),
                expected: "a table",
            }),
        ),
    ];
    for (text, expected) in rows {
        assert_eq!(
            parse_config(text).map(|config| config.watch.poll),
            expected,
            "for {text:?}"
        );
    }
}

/// Proves the default `WatchConfig` holds every default.
///
/// Covers: rust-config/watch-poll
#[test]
fn watch_default() {
    assert_eq!(
        WatchConfig::default(),
        WatchConfig {
            poll: Duration::from_secs(30),
            restart_delay: Duration::from_secs(5),
            restart_max_delay: Duration::from_secs(300),
            stop_wait: Duration::from_secs(15),
            log_max_bytes: 10_485_760,
        }
    );
}
