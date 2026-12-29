//! Timeout and concurrency tests: the defaults, every key set and every
//! error the shared integer rule reports.

use std::time::Duration;

use osq_kernel_config::{ConfigError, Timeouts, parse_config};

/// Proves the default concurrency and every default timeout.
///
/// Covers: rust-config/timeout-defaults
#[test]
fn timeout_defaults() {
    let expected = Timeouts {
        stale_lock: Duration::from_mins(45),
        task_timeout: Duration::from_mins(30),
        verify_timeout: Duration::from_secs(600),
        harness_preflight: Duration::from_secs(10),
        harness_kill_grace: Duration::from_millis(5000),
        git: Duration::from_secs(10),
        git_commit: Duration::from_secs(120),
        git_remote: Duration::from_secs(120),
        git_worktree_remove: Duration::from_mins(30),
        change_lock_wait: Duration::from_secs(30),
        change_lock_retry: Duration::from_millis(100),
        task_stall: Duration::from_mins(15),
        output_poll: Duration::from_millis(200),
    };
    let texts = [
        "",
        "[timeouts]",
        "maxConcurrency = 1\n[timeouts]\ngitSeconds = 10",
    ];
    for text in texts {
        let config = parse_config(text).expect("the text is valid");
        assert_eq!(config.max_concurrency, 1);
        assert_eq!(config.timeouts, expected);
    }
}

/// Proves every timeout key is read with its own unit.
///
/// Covers: rust-config/every-timeout-set
#[test]
fn every_timeout_set() {
    let text = "maxConcurrency = 3\n[timeouts]\nstaleLockSeconds = 3600\n\
        taskTimeoutSeconds = 2400\nverifyTimeoutSeconds = 900\n\
        harnessPreflightSeconds = 20\nharnessKillGracePeriodMs = 2500\n\
        gitSeconds = 15\ngitCommitSeconds = 180\ngitRemoteSeconds = 240\n\
        gitWorktreeRemoveSeconds = 600\n\
        changeLockWaitSeconds = 45\nchangeLockRetryMs = 250\ntaskStallSeconds = 300\n\
        outputPollMs = 50";
    let config = parse_config(text).expect("the text is valid");
    assert_eq!(config.max_concurrency, 3);
    assert_eq!(
        config.timeouts,
        Timeouts {
            stale_lock: Duration::from_secs(3600),
            task_timeout: Duration::from_mins(40),
            verify_timeout: Duration::from_mins(15),
            harness_preflight: Duration::from_secs(20),
            harness_kill_grace: Duration::from_millis(2500),
            git: Duration::from_secs(15),
            git_commit: Duration::from_secs(180),
            git_remote: Duration::from_secs(240),
            git_worktree_remove: Duration::from_secs(600),
            change_lock_wait: Duration::from_secs(45),
            change_lock_retry: Duration::from_millis(250),
            task_stall: Duration::from_secs(300),
            output_poll: Duration::from_millis(50),
        }
    );
}

/// One `InvalidValue` error with the positive-integer reason.
fn invalid(key: &str) -> ConfigError {
    ConfigError::InvalidValue {
        key: key.to_owned(),
        reason: "must be a positive integer".to_owned(),
    }
}

/// One `WrongType` error with `expected` as its expected type.
fn wrong(key: &str, expected: &'static str) -> ConfigError {
    ConfigError::WrongType {
        key: key.to_owned(),
        expected,
    }
}

/// Proves every timeout and concurrency error row.
///
/// Covers: rust-config/timeout-errors
#[test]
fn timeout_errors() {
    let rows = [
        ("maxConcurrency = 0", invalid("maxConcurrency")),
        (
            "maxConcurrency = \"3\"",
            wrong("maxConcurrency", "an integer"),
        ),
        ("timeouts = 5", wrong("timeouts", "a table")),
        (
            "[timeouts]\ngitSecs = 5",
            ConfigError::UnknownKey {
                key: "timeouts.gitSecs".to_owned(),
            },
        ),
        (
            "[timeouts]\ngitSeconds = 1.5",
            wrong("timeouts.gitSeconds", "an integer"),
        ),
        (
            "[timeouts]\ngitSeconds = -1",
            invalid("timeouts.gitSeconds"),
        ),
        (
            "[timeouts]\nstaleLockSeconds = 0\ngitSeconds = 0",
            invalid("timeouts.staleLockSeconds"),
        ),
        (
            "[timeouts]\nzzz = 1\ngitSeconds = 0",
            ConfigError::UnknownKey {
                key: "timeouts.zzz".to_owned(),
            },
        ),
        (
            "[timeouts]\ngitWorktreeRemoveSeconds = 0",
            invalid("timeouts.gitWorktreeRemoveSeconds"),
        ),
        (
            "[timeouts]\nchangeLockWaitSeconds = 0",
            invalid("timeouts.changeLockWaitSeconds"),
        ),
        (
            "[timeouts]\nchangeLockRetryMs = \"1\"",
            wrong("timeouts.changeLockRetryMs", "an integer"),
        ),
        (
            "[timeouts]\ntaskStallSeconds = 0",
            invalid("timeouts.taskStallSeconds"),
        ),
        (
            "[timeouts]\noutputPollMs = 0",
            invalid("timeouts.outputPollMs"),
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
