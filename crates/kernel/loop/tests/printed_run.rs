//! Proves what a command run prints.

use osq_core::{FeatureError, Output};
use osq_kernel_loop::{CommandRun, ReactionFailure};

/// A reaction failure that makes the printed code 1.
fn failure() -> ReactionFailure {
    ReactionFailure {
        feature: "seen".to_owned(),
        event: String::new(),
        change: "001-a".to_owned(),
        message: "bad".to_owned(),
    }
}

/// Builds a command run from its result, warnings and failures.
fn run(
    result: Result<Output, FeatureError>,
    warnings: &[&str],
    failures: Vec<ReactionFailure>,
) -> CommandRun {
    CommandRun {
        result,
        failures,
        warnings: warnings
            .iter()
            .map(|warning| (*warning).to_owned())
            .collect(),
    }
}

/// Proves every row of "Printed runs".
///
/// Covers: rust-loop/printed-runs
#[test]
fn printed_runs() {
    let output = Output::with_code("out\n", 3).with_stderr(["a", "b"]);
    let printed = run(Ok(output), &[], Vec::new()).printed();
    assert_eq!(printed.stdout, "out\n", "first row");
    assert_eq!(printed.stderr, "a\nb\n", "first row");
    assert_eq!(printed.code, 3, "first row");

    let printed = run(Ok(Output::text("out\n")), &["w1", "w2"], vec![failure()]).printed();
    assert_eq!(printed.stdout, "out\n", "second row");
    assert_eq!(
        printed.stderr, "w1\nw2\nseen could not deliver to 001-a: bad\n",
        "second row"
    );
    assert_eq!(printed.code, 1, "second row");

    let error = || FeatureError::failed("land", "no").with_stderr(["a"]);
    let printed = run(Err(error()), &["w1", "w2"], vec![failure()]).printed();
    assert_eq!(printed.stdout, "", "third row");
    assert_eq!(
        printed.stderr, "a\nland failed: no\nw1\nw2\nseen could not deliver to 001-a: bad\n",
        "third row"
    );
    assert_eq!(printed.code, 1, "third row");

    let printed = run(Err(error()), &[], Vec::new()).printed();
    assert_eq!(printed.stdout, "", "fourth row");
    assert_eq!(printed.stderr, "a\nland failed: no\n", "fourth row");
    assert_eq!(printed.code, 1, "fourth row");
}
