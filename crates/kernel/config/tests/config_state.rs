//! State tests: the `[state]` table and its keys.

use osq_kernel_config::{ConfigError, parse_config};

/// The error a refused `state.database` value gives.
fn bad_database() -> Result<Option<String>, ConfigError> {
    Err(ConfigError::InvalidValue {
        key: "state.database".to_owned(),
        reason: "must hold only small letters, digits and hyphens".to_owned(),
    })
}

/// Proves every row of the state keys table.
///
/// Covers: rust-config/state-keys
#[test]
fn state_keys() {
    let rows: [(&str, Result<Option<String>, ConfigError>); 10] = [
        ("", Ok(None)),
        ("[state]", Ok(None)),
        (
            "[state]\ndatabase = \"osq-7f3a\"",
            Ok(Some("osq-7f3a".to_owned())),
        ),
        ("[state]\ndatabase = \"\"", bad_database()),
        ("[state]\ndatabase = \"../other\"", bad_database()),
        ("[state]\ndatabase = \"Osq\"", bad_database()),
        ("[state]\ndatabase = \"a b\"", bad_database()),
        (
            "[state]\ndatabase = 7",
            Err(ConfigError::WrongType {
                key: "state.database".to_owned(),
                expected: "a string",
            }),
        ),
        (
            "[state]\nfile = \"a\"",
            Err(ConfigError::UnknownKey {
                key: "state.file".to_owned(),
            }),
        ),
        (
            "state = \"a\"",
            Err(ConfigError::WrongType {
                key: "state".to_owned(),
                expected: "a table",
            }),
        ),
    ];
    for (text, expected) in rows {
        assert_eq!(
            parse_config(text).map(|config| config.state.database),
            expected,
            "for {text:?}"
        );
    }
}

/// Proves `state` is read after `notices`.
///
/// Covers: rust-config/state-keys
#[test]
fn state_is_read_last() {
    let error = parse_config("[notices]\nshown = 1\n[state]\nfile = \"a\"")
        .expect_err("both tables hold an unknown key");
    assert_eq!(
        error,
        ConfigError::UnknownKey {
            key: "notices.shown".to_owned(),
        }
    );
}
