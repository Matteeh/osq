//! Proves the stderr lines an `Output` and a `FeatureError` carry.

use osq_core::{FeatureError, Output};

/// Proves every row of "Stderr lines on output and errors".
///
/// Covers: rust-core/stderr-lines-on-output-and-errors
#[test]
fn stderr_lines_on_output_and_errors() {
    let plain = Output::text("a");
    assert!(plain.stderr.is_empty(), "text has no stderr lines");

    let coded = Output::with_code("a", 1);
    assert!(coded.stderr.is_empty(), "with_code has no stderr lines");

    let output = coded.with_stderr(["one", "two"]);
    assert_eq!(output.text, "a");
    assert_eq!(output.code, 1);
    assert_eq!(output.stderr, ["one", "two"]);

    let failed = FeatureError::failed("sync", "stopped");
    assert!(failed.stderr().is_empty(), "failed has no stderr lines");
    assert_eq!(failed.to_string(), "sync failed: stopped");

    let reported = FeatureError::failed("sync", "stopped").with_stderr(["main has 1 new commit"]);
    assert_eq!(reported.stderr(), ["main has 1 new commit"]);
    assert_eq!(reported.to_string(), "sync failed: stopped");

    let usage = FeatureError::usage("sync", "needs an id");
    let unchanged = usage.clone().with_stderr(["x"]);
    assert!(unchanged.stderr().is_empty(), "usage keeps no stderr lines");
    assert_eq!(unchanged, usage);
    assert_eq!(unchanged.to_string(), "usage of sync: needs an id");
}
