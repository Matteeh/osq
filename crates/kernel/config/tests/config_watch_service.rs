//! Watch service tests: the four service keys and their defaults, values and
//! errors.

use std::time::Duration;

use osq_kernel_config::{ConfigError, WatchConfig, parse_config};

/// The default watch settings "Watch service keys" names.
fn default_watch() -> WatchConfig {
    WatchConfig {
        poll: Duration::from_secs(30),
        restart_delay: Duration::from_secs(5),
        restart_max_delay: Duration::from_secs(300),
        stop_wait: Duration::from_secs(15),
        log_max_bytes: 10_485_760,
    }
}

/// One `InvalidValue` error with the positive-integer reason.
fn invalid(key: &str) -> ConfigError {
    ConfigError::InvalidValue {
        key: key.to_owned(),
        reason: "must be a positive integer".to_owned(),
    }
}

/// Proves every watch service row: the default, all four keys and every error.
///
/// Covers: rust-config/watch-service-keys
#[test]
fn watch_service_keys() {
    assert_eq!(
        parse_config("").map(|config| config.watch),
        Ok(default_watch()),
        "for \"\""
    );
    let set = "[watch]\nrestartDelaySeconds = 1\nrestartMaxDelaySeconds = 2\n\
        stopWaitSeconds = 3\nlogMaxBytes = 4";
    assert_eq!(
        parse_config(set).map(|config| config.watch),
        Ok(WatchConfig {
            poll: Duration::from_secs(30),
            restart_delay: Duration::from_secs(1),
            restart_max_delay: Duration::from_secs(2),
            stop_wait: Duration::from_secs(3),
            log_max_bytes: 4,
        }),
        "for {set:?}"
    );
    let rows = [
        (
            "[watch]\nrestartDelaySeconds = 0",
            invalid("watch.restartDelaySeconds"),
        ),
        (
            "[watch]\nrestartMaxDelaySeconds = 0",
            invalid("watch.restartMaxDelaySeconds"),
        ),
        (
            "[watch]\nstopWaitSeconds = -1",
            invalid("watch.stopWaitSeconds"),
        ),
        (
            "[watch]\nlogMaxBytes = \"big\"",
            ConfigError::WrongType {
                key: "watch.logMaxBytes".to_owned(),
                expected: "an integer",
            },
        ),
        (
            "[watch]\nbuildSettleSeconds = 10",
            ConfigError::UnknownKey {
                key: "watch.buildSettleSeconds".to_owned(),
            },
        ),
    ];
    for (text, expected) in rows {
        assert_eq!(
            parse_config(text).map(|config| config.watch),
            Err(expected),
            "for {text:?}"
        );
    }
}
