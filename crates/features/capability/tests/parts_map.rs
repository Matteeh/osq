//! Proves the split-map reader: its targets and the messages it refuses with.

use osq_feature_capability::{MoveTarget, read_move_map};

/// The map of "Map targets", written with `\n` escapes.
const TARGETS: &str = "counting:\n  purpose: \" Counts \"\n  source: [src/counting/**, \" \", 7]\n  group: tally\n  requirements: [Count]\npricing:\n  requirements: [\" Price \"]\n";

/// The target the map's first entry declares.
fn counting() -> MoveTarget {
    MoveTarget {
        name: "counting".to_string(),
        group: Some("tally".to_string()),
        purpose: Some("Counts".to_string()),
        source: Some(vec!["src/counting/**".to_string()]),
        requirements: vec!["Count".to_string()],
    }
}

/// The target the map's second entry declares.
fn pricing() -> MoveTarget {
    MoveTarget {
        name: "pricing".to_string(),
        group: None,
        purpose: None,
        source: None,
        requirements: vec!["Price".to_string()],
    }
}

/// Proves "Map targets", including the trimmed and dropped texts.
///
/// Covers: rust-capability/map-targets
#[test]
fn map_targets() {
    let targets = read_move_map(TARGETS).expect("the map reads");
    assert_eq!(targets, vec![counting(), pricing()]);
}

/// Proves every row of "Map text refusals".
///
/// Covers: rust-capability/map-text-refusals
#[test]
fn map_text_refusals() {
    let cases = [
        ("{}", "the map must name at least one capability"),
        ("[a]", "the map must name at least one capability"),
        ("a: [", "the map must name at least one capability"),
        (
            "counting: { purpose: P, source: [s], requirements: [] }",
            "map entry counting lists no requirement",
        ),
        (
            "counting: { purpose: P, source: [s] }",
            "map entry counting lists no requirement",
        ),
        (
            "counting: { requirements: [\" \"] }",
            "map entry counting lists no requirement",
        ),
        (
            "counting: { purpose: P, source: [s], requirements: [Count, Count] }",
            "requirement \"Count\" is mapped twice",
        ),
        (
            "a: { requirements: [Count] }\nb: { requirements: [Count] }",
            "requirement \"Count\" is mapped twice",
        ),
        (
            "counting: { purpose: P, source: [s], requirements: [Code ownership] }",
            "Code ownership is generated; leave it out of the map",
        ),
    ];
    for (text, message) in cases {
        let error = read_move_map(text).expect_err("the map is refused");
        assert_eq!(error, message, "map: {text:?}");
    }
}

/// Proves that a non-string or duplicate top-level key reads as no capability.
///
/// Covers: rust-capability/map-text-refusals
#[test]
fn map_key_refusals() {
    for text in [
        "1: { requirements: [Count] }",
        "a: { requirements: [Count] }\na: { requirements: [Price] }",
    ] {
        let error = read_move_map(text).expect_err("the map is refused");
        assert_eq!(
            error, "the map must name at least one capability",
            "map: {text:?}"
        );
    }
}
