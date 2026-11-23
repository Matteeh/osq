//! Named planner tests: whether `osq.toml` holds a `[planner]` table.

use osq_kernel_config::{Config, parse_config};

/// Proves `planner_named` follows whether the text holds a `[planner]` table.
///
/// Covers: rust-config/planner-named-or-following
#[test]
fn planner_named_or_following() {
    let rows = [
        ("", false),
        (
            "[executor]\nharness = \"pi\"\nmodel = \"deepseek-flash\"",
            false,
        ),
        (
            "[planner]\nharness = \"pi\"\nmodel = \"deepseek-v4-pro\"",
            true,
        ),
        (
            "[executor]\nharness = \"pi\"\n[planner]\nharness = \"claude\"\nmodel = \"claude-opus-5-5\"",
            true,
        ),
    ];
    for (text, named) in rows {
        let config = parse_config(text).expect("the text is valid");
        assert_eq!(config.planner_named, named, "for {text:?}");
    }
}

/// Proves `Config::default()` holds no named planner.
///
/// Covers: rust-config/planner-named-or-following
#[test]
fn default_is_not_named() {
    assert!(!Config::default().planner_named);
}
