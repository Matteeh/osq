//! Proves the stacked approval rule: its line parser, archive checks and
//! decisions, every row of the rust-core "Stack cut rule" scenarios.

use osq_core::event::RegressionReason;
use osq_core::{
    DependencyState, StackCut, StackedOnLine, decide_stack_cut, parse_stacked_on,
    stack_archive_checks,
};

/// A declared `.run/stacked-on` line.
fn declared(folder: &str, hash: &str) -> StackedOnLine {
    StackedOnLine {
        folder: folder.to_owned(),
        hash: hash.to_owned(),
        overlap: None,
    }
}

/// An overlap `.run/stacked-on` line for the capability `orders`.
fn overlap(folder: &str, hash: &str) -> StackedOnLine {
    StackedOnLine {
        folder: folder.to_owned(),
        hash: hash.to_owned(),
        overlap: Some(vec!["orders".to_owned()]),
    }
}

/// A held archive-check pair.
fn held(candidate: &str, other: &str) -> (String, String) {
    (candidate.to_owned(), other.to_owned())
}

/// A cut decision at `base`.
fn cut(base: &str) -> StackCut {
    StackCut::Cut {
        base: base.to_owned(),
    }
}

/// A `dependency_changed` halt whose detail is `folder <detail>; approve 003 again`.
fn changed(folder: &str, detail: &str) -> StackCut {
    StackCut::Halt {
        reason: RegressionReason::DependencyChanged,
        detail: format!("{folder} {detail}; approve 003 again"),
    }
}

/// A `dependency_diverged` halt for the folders in the row.
fn diverged() -> StackCut {
    StackCut::Halt {
        reason: RegressionReason::DependencyDiverged,
        detail: "001-a and 002-b archived on separate branches; land one and approve 003 again"
            .to_owned(),
    }
}

/// Checks one "Stack cut decisions" row against the id `003` and `main`.
fn check(
    lines: &[StackedOnLine],
    states: &[DependencyState],
    held: &[(String, String)],
    expected: &StackCut,
) {
    assert_eq!(
        &decide_stack_cut("003", lines, states, "main", held),
        expected
    );
}

/// Proves every row of "Stacked-on lines".
///
/// Covers: rust-core/stacked-on-lines
#[test]
fn stacked_on_lines() {
    let text = "001-a sha256:1\n  002-b   sha256:2  overlap  orders,,billing \n\
                003-c\n004-d sha256:4 overlap\n005-e sha256:5 other x\n";
    let lines = parse_stacked_on(text);
    let expected = vec![
        StackedOnLine {
            folder: "001-a".to_owned(),
            hash: "sha256:1".to_owned(),
            overlap: None,
        },
        StackedOnLine {
            folder: "002-b".to_owned(),
            hash: "sha256:2".to_owned(),
            overlap: Some(vec!["orders".to_owned(), "billing".to_owned()]),
        },
        StackedOnLine {
            folder: "004-d".to_owned(),
            hash: "sha256:4".to_owned(),
            overlap: None,
        },
        StackedOnLine {
            folder: "005-e".to_owned(),
            hash: "sha256:5".to_owned(),
            overlap: None,
        },
    ];
    assert_eq!(lines, expected);
}

/// Proves the declared-line rows of "Stack cut decisions".
///
/// Covers: rust-core/stack-cut-decisions
#[test]
fn stack_cut_decisions_declared() {
    let a = || declared("001-a", "sha256:1");
    let b = || declared("002-b", "sha256:2");
    let landed = || DependencyState::Landed;
    let unapproved = || DependencyState::Unapproved;
    let approved = |hash: &str| DependencyState::Approved(hash.to_owned());
    let archived = |hash: &str| DependencyState::Archived(hash.to_owned());
    check(&[], &[], &[], &cut("main"));
    check(&[a()], &[landed()], &[], &cut("main"));
    check(&[a()], &[approved("sha256:1")], &[], &StackCut::Wait);
    check(
        &[a()],
        &[unapproved()],
        &[],
        &changed("001-a", "was rejected or is no longer approved"),
    );
    check(
        &[a()],
        &[approved("sha256:9")],
        &[],
        &changed("001-a", "was approved again after 003"),
    );
    check(
        &[a()],
        &[archived("sha256:9")],
        &[],
        &changed("001-a", "was approved again after 003"),
    );
    check(
        &[a(), b()],
        &[archived("sha256:1"), archived("sha256:2")],
        &[],
        &diverged(),
    );
    check(
        &[a(), b()],
        &[archived("sha256:1"), archived("sha256:2")],
        &[held("002-b", "001-a")],
        &cut("osq/002-b"),
    );
    check(
        &[a(), b()],
        &[archived("sha256:1"), landed()],
        &[],
        &cut("osq/001-a"),
    );
    check(
        &[a(), b()],
        &[unapproved(), approved("sha256:2")],
        &[],
        &changed("001-a", "was rejected or is no longer approved"),
    );
}

/// Proves the overlap-line rows of "Stack cut decisions".
///
/// Covers: rust-core/stack-cut-decisions
#[test]
fn stack_cut_decisions_overlaps() {
    let a = || overlap("001-a", "sha256:1");
    let b = || overlap("002-b", "sha256:2");
    let landed = || DependencyState::Landed;
    let approved = |hash: &str| DependencyState::Approved(hash.to_owned());
    let archived = |hash: &str| DependencyState::Archived(hash.to_owned());
    check(&[a()], &[DependencyState::Unapproved], &[], &cut("main"));
    check(&[a()], &[approved("sha256:9")], &[], &StackCut::Wait);
    check(
        &[a(), b()],
        &[archived("sha256:9"), archived("sha256:2")],
        &[],
        &StackCut::Wait,
    );
    check(
        &[a(), b()],
        &[landed(), archived("sha256:2")],
        &[],
        &StackCut::Wait,
    );
    check(
        &[a(), b()],
        &[landed(), archived("sha256:2")],
        &[held("002-b", "001-a")],
        &cut("osq/002-b"),
    );
    check(&[a(), b()], &[landed(), landed()], &[], &cut("main"));
}

/// Checks one "Archive checks" row against its expected pairs.
fn check_archives(lines: &[StackedOnLine], states: &[DependencyState], expected: &[(&str, &str)]) {
    let pairs = stack_archive_checks(lines, states);
    let expected: Vec<(String, String)> = expected
        .iter()
        .map(|(candidate, other)| ((*candidate).to_owned(), (*other).to_owned()))
        .collect();
    assert_eq!(pairs, expected);
}

/// Proves every row of "Archive checks", with `c` the overlap line for `orders`.
///
/// Covers: rust-core/archive-checks
#[test]
fn archive_checks() {
    let a = || declared("001-a", "sha256:1");
    let b = || declared("002-b", "sha256:2");
    let c = || overlap("003-c", "sha256:3");
    let landed = || DependencyState::Landed;
    let archived = |hash: &str| DependencyState::Archived(hash.to_owned());
    check_archives(&[a()], &[archived("sha256:1")], &[]);
    check_archives(
        &[a(), b()],
        &[archived("sha256:1"), archived("sha256:2")],
        &[("001-a", "002-b"), ("002-b", "001-a")],
    );
    check_archives(
        &[a(), b(), c()],
        &[archived("sha256:1"), landed(), landed()],
        &[("001-a", "003-c")],
    );
    check_archives(
        &[a(), overlap("002-b", "sha256:2")],
        &[landed(), DependencyState::Unapproved],
        &[],
    );
}
