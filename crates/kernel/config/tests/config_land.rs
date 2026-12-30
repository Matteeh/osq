//! Land tests: the default mode, every `[land]` error and a `land` that is
//! not a table.

use osq_core::LandMode;
use osq_kernel_config::{ConfigError, LandConfig, parse_config};

/// Proves the land default is `auto`, absent or written.
///
/// Covers: rust-config/land-default
#[test]
fn land_default() {
    let texts = ["", "[land]", "[land]\ndefault = \"auto\""];
    for text in texts {
        let config = parse_config(text).expect("the text is valid");
        assert_eq!(
            config.land,
            LandConfig {
                default: LandMode::Auto,
                manual_for: Vec::new(),
            }
        );
    }
}

/// Proves `[land] default = "manual"` is `LandMode::Manual`.
///
/// Covers: rust-config/land-default
#[test]
fn land_default_manual() {
    let config = parse_config("[land]\ndefault = \"manual\"").expect("the mode is valid");
    assert_eq!(config.land.default, LandMode::Manual);
}

/// Proves every `[land]` error row.
///
/// Covers: rust-config/land-default
#[test]
fn land_errors() {
    let rows = [
        (
            "land = \"auto\"",
            ConfigError::WrongType {
                key: "land".to_owned(),
                expected: "a table",
            },
        ),
        (
            "[land]\ndefault = \"later\"",
            ConfigError::InvalidValue {
                key: "land.default".to_owned(),
                reason: "must be \"auto\" or \"manual\"".to_owned(),
            },
        ),
        (
            "[land]\ndefault = 1",
            ConfigError::WrongType {
                key: "land.default".to_owned(),
                expected: "a string",
            },
        ),
        (
            "[land]\nmode = \"auto\"",
            ConfigError::UnknownKey {
                key: "land.mode".to_owned(),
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

/// Proves the patterns of `land.manualFor` are kept in order, and that every
/// other value is refused.
///
/// Covers: rust-config/paths-a-person-lands
#[test]
fn paths_a_person_lands() {
    let config =
        parse_config("[land]\nmanualFor = [\"packages/**\", \"docs/\"]").expect("the paths read");
    assert_eq!(config.land.manual_for, ["packages/**", "docs/"]);
    assert_eq!(config.land.default, LandMode::Auto);

    for value in ["\"packages/**\"", "[1]", "[\"packages/**\", \" \"]"] {
        assert_eq!(
            parse_config(&format!("[land]\nmanualFor = {value}")).expect_err("the value must fail"),
            ConfigError::InvalidValue {
                key: "land.manualFor".to_owned(),
                reason: "must be a list of scope patterns, each not blank".to_owned(),
            },
            "{value}"
        );
    }
}
