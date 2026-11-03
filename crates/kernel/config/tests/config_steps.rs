//! Config reading step tests: the first problem is the one returned when
//! adjacent keys in different steps both hold a value of the wrong type.

use osq_kernel_config::{ConfigError, parse_config};

/// The key of the first error `text` gives.
fn error_key(text: &str) -> String {
    match parse_config(text).expect_err("the text holds a wrong type") {
        ConfigError::WrongType { key, .. }
        | ConfigError::UnknownKey { key }
        | ConfigError::InvalidValue { key, .. } => key,
        error => panic!("expected an error naming a key, got {error}"),
    }
}

/// Proves the first problem in reading order survives a step boundary.
///
/// Covers: rust-config/first-problem-across-steps
#[test]
fn first_problem_across_steps() {
    let rows = [
        ("maxConcurrency = \"x\"\ntimeouts = 1", "maxConcurrency"),
        ("vcs = 1\nexecutor = 1", "vcs"),
        ("validator = 1\npi = 1", "validator"),
        ("claude = 1\nlimits = 1", "claude"),
        ("planning = 1\nbannedWords = 1", "planning"),
        ("traceability = 1\nland = 1", "traceability"),
    ];
    for (text, key) in rows {
        assert_eq!(error_key(text), key, "text: {text}");
    }
}
