//! Proves the findings file, stable ids, overrides and verdicts by rule.

use std::fs;
use std::path::{Path, PathBuf};

use osq_kernel_agents::{
    Anchor, Finding, FindingsError, GateExit, Override, Severity, Verdict, gate_verdict,
    parse_findings, read_overrides,
};

/// The first 12 hex digits of `error\nsrc/a.rs:3\nno test`.
const FILE_ERROR_ID: &str = "ac7e521b0588";
/// The first 12 hex digits of `warning\norders: Totals\nvague`.
const WARNING_ID: &str = "59b261a97523";
/// The first 12 hex digits of `error\n\nslow`.
const UNANCHORED_ID: &str = "df413181b995";

/// One file-anchored error with a padded problem.
const FILE_ERROR: &str = r#"{"findings": [{"severity": "error", "anchor": {"file": "src/a.rs", "line": 3}, "problem": " no test ", "suggestion": "add one"}]}"#;
/// One requirement-anchored warning.
const REQUIREMENT_WARNING: &str = r#"{"findings": [{"severity": "warning", "anchor": {"capability": "orders", "requirement": "Totals"}, "problem": "vague", "suggestion": "name the rounding"}]}"#;
/// One unanchored error.
const UNANCHORED_ERROR: &str =
    r#"{"findings": [{"severity": "error", "problem": "slow", "suggestion": "cache it"}]}"#;
/// The file error followed by the requirement warning.
const TWO_FINDINGS: &str = r#"{"findings": [{"severity": "error", "anchor": {"file": "src/a.rs", "line": 3}, "problem": "no test", "suggestion": "add one"}, {"severity": "warning", "anchor": {"capability": "orders", "requirement": "Totals"}, "problem": "vague", "suggestion": "name the rounding"}]}"#;
/// The same two findings in the other order.
const TWO_REVERSED: &str = r#"{"findings": [{"severity": "warning", "anchor": {"capability": "orders", "requirement": "Totals"}, "problem": "vague", "suggestion": "name the rounding"}, {"severity": "error", "anchor": {"file": "src/a.rs", "line": 3}, "problem": "no test", "suggestion": "add one"}]}"#;
/// The same two findings with the file error's suggestion changed.
const TWO_CHANGED_SUGGESTION: &str = r#"{"findings": [{"severity": "error", "anchor": {"file": "src/a.rs", "line": 3}, "problem": "no test", "suggestion": "write a test"}, {"severity": "warning", "anchor": {"capability": "orders", "requirement": "Totals"}, "problem": "vague", "suggestion": "name the rounding"}]}"#;
/// An empty findings file.
const NO_FINDINGS: &str = r#"{"findings": []}"#;

/// Parses text that the test expects to read.
fn parsed(text: &str) -> Vec<Finding> {
    parse_findings(text).expect("the findings file reads")
}

/// The display of the error a findings text gives.
fn text_error(text: &str) -> String {
    parse_findings(text)
        .expect_err("the findings file is refused")
        .to_string()
}

/// A finding's id.
fn finding_ids(findings: &[Finding]) -> Vec<String> {
    findings.iter().map(|finding| finding.id.clone()).collect()
}

/// The ids of findings the test names directly.
fn named_ids(findings: &[&Finding]) -> Vec<String> {
    findings.iter().map(|finding| finding.id.clone()).collect()
}

/// Proves every row's findings text gives the row's result.
///
/// Covers: rust-agents/findings-parsed
#[test]
fn findings_parsed() {
    no_findings();
    file_anchored_error();
    requirement_anchored_warning();
    unanchored_error();
    invalid_texts();
}

/// Proves an empty array is a run with no findings.
fn no_findings() {
    assert_eq!(parsed(NO_FINDINGS), Vec::new());
}

/// Proves a file anchor, trimmed strings and the exact id read.
fn file_anchored_error() {
    let expected = Finding {
        id: FILE_ERROR_ID.to_owned(),
        severity: Severity::Error,
        anchor: Some(Anchor::File {
            path: "src/a.rs".to_owned(),
            line: 3,
        }),
        problem: "no test".to_owned(),
        suggestion: "add one".to_owned(),
    };
    assert_eq!(parsed(FILE_ERROR), vec![expected]);
}

/// Proves a requirement anchor and its exact id read.
fn requirement_anchored_warning() {
    let expected = Finding {
        id: WARNING_ID.to_owned(),
        severity: Severity::Warning,
        anchor: Some(Anchor::Requirement {
            capability: "orders".to_owned(),
            requirement: "Totals".to_owned(),
        }),
        problem: "vague".to_owned(),
        suggestion: "name the rounding".to_owned(),
    };
    assert_eq!(parsed(REQUIREMENT_WARNING), vec![expected]);
}

/// Proves an error may have no anchor and keeps its exact id.
fn unanchored_error() {
    let expected = Finding {
        id: UNANCHORED_ID.to_owned(),
        severity: Severity::Error,
        anchor: None,
        problem: "slow".to_owned(),
        suggestion: "cache it".to_owned(),
    };
    assert_eq!(parsed(UNANCHORED_ERROR), vec![expected]);
}

/// Proves each invalid text names its first problem.
fn invalid_texts() {
    let valid = r#"{"severity": "warning", "problem": "vague", "suggestion": "name it"}"#;
    let second_invalid = format!(
        r#"{{"findings": [{valid}, {{"severity": "fatal", "problem": "x", "suggestion": "y"}}]}}"#
    );
    let rows = [
        ("not json", "not JSON"),
        (r#"{"results": []}"#, "no findings array"),
        ("[]", "no findings array"),
        (r#"{"findings": {}}"#, "no findings array"),
        (
            r#"{"findings": [{"severity": "fatal", "problem": "x", "suggestion": "y"}]}"#,
            "finding 1: severity is missing or invalid",
        ),
        (
            r#"{"findings": [{"severity": "error", "anchor": {"file": "a.rs", "line": 0}, "problem": "x", "suggestion": "y"}]}"#,
            "finding 1: anchor is missing or invalid",
        ),
        (
            r#"{"findings": [{"severity": "error", "anchor": {"file": "a.rs", "line": -1}, "problem": "x", "suggestion": "y"}]}"#,
            "finding 1: anchor is missing or invalid",
        ),
        (
            r#"{"findings": [{"severity": "error", "anchor": {"file": "a.rs"}, "problem": "x", "suggestion": "y"}]}"#,
            "finding 1: anchor is missing or invalid",
        ),
        (
            r#"{"findings": [{"severity": "warning", "anchor": {"capability": "orders"}, "problem": "x", "suggestion": "y"}]}"#,
            "finding 1: anchor is missing or invalid",
        ),
        (
            r#"{"findings": [{"severity": "error", "problem": "", "suggestion": "y"}]}"#,
            "finding 1: problem is missing or invalid",
        ),
        (
            r#"{"findings": [{"severity": "error", "problem": "x"}]}"#,
            "finding 1: suggestion is missing or invalid",
        ),
        (
            r#"{"findings": [1]}"#,
            "finding 1: severity is missing or invalid",
        ),
        (
            second_invalid.as_str(),
            "finding 2: severity is missing or invalid",
        ),
    ];
    for (text, expected) in rows {
        assert_eq!(text_error(text), expected, "for {text}");
    }
}

/// Proves an id survives order and suggestion but differs between findings.
///
/// Covers: rust-agents/finding-ids-are-stable
#[test]
fn finding_ids_are_stable() {
    let forward = finding_ids(&parsed(TWO_FINDINGS));
    let reversed = finding_ids(&parsed(TWO_REVERSED));
    let changed = finding_ids(&parsed(TWO_CHANGED_SUGGESTION));
    assert_eq!(forward, [FILE_ERROR_ID, WARNING_ID]);
    assert_eq!(reversed, [WARNING_ID, FILE_ERROR_ID]);
    assert_eq!(changed, [FILE_ERROR_ID, WARNING_ID]);
    assert_ne!(forward[0], forward[1]);
    for id in forward {
        assert_eq!(id.len(), 12);
        assert!(
            id.bytes()
                .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
        );
    }
}

/// A fresh folder for one overrides test under `CARGO_TARGET_TMPDIR`.
fn override_folder() -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("gate_findings_tests")
        .join("overrides_read");
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("the test folder is created");
    folder
}

/// Proves valid override lines read in order and invalid lines are passed over.
///
/// Covers: rust-agents/overrides-read
#[test]
fn overrides_read() {
    let folder = override_folder();
    let record = folder.join("overrides.jsonl");
    let lines = [
        r#"{"finding": "aaaaaaaaaaaa", "reason": "known flake"}"#,
        "not json",
        r#"{"finding": "cccccccccccc", "reason": ""}"#,
        "",
        "[]",
        r#"{"finding": "bbbbbbbbbbbb", "reason": "documented"}"#,
        r#"{"finding": "dddddddddddd"}"#,
    ];
    fs::write(&record, format!("{}\n", lines.join("\n"))).expect("the override record is written");
    let expected = vec![
        Override {
            finding: "aaaaaaaaaaaa".to_owned(),
            reason: "known flake".to_owned(),
        },
        Override {
            finding: "bbbbbbbbbbbb".to_owned(),
            reason: "documented".to_owned(),
        },
    ];
    assert_eq!(read_overrides(&record), expected);
    assert_eq!(read_overrides(&folder.join("missing.jsonl")), Vec::new());
}

/// A file-anchored finding with one problem.
fn file_finding(severity: &str, path: &str, line: u64, problem: &str) -> Finding {
    let text = format!(
        r#"{{"findings": [{{"severity": "{severity}", "anchor": {{"file": "{path}", "line": {line}}}, "problem": "{problem}", "suggestion": "s"}}]}}"#
    );
    parsed(&text).remove(0)
}

/// A requirement-anchored finding with one problem.
fn requirement_finding(severity: &str, problem: &str) -> Finding {
    let text = format!(
        r#"{{"findings": [{{"severity": "{severity}", "anchor": {{"capability": "orders", "requirement": "Totals"}}, "problem": "{problem}", "suggestion": "s"}}]}}"#
    );
    parsed(&text).remove(0)
}

/// An unanchored finding with one problem.
fn loose_finding(severity: &str, problem: &str) -> Finding {
    let text = format!(
        r#"{{"findings": [{{"severity": "{severity}", "problem": "{problem}", "suggestion": "s"}}]}}"#
    );
    parsed(&text).remove(0)
}

/// An override naming one finding.
fn override_of(finding: &Finding) -> Override {
    Override {
        finding: finding.id.clone(),
        reason: "known".to_owned(),
    }
}

/// Asserts a pass with these warnings and overridden findings.
fn expect_pass(verdict: Verdict, warnings: &[&Finding], overridden: &[&Finding]) {
    match verdict {
        Verdict::Pass {
            warnings: got,
            overridden: got_overridden,
        } => {
            assert_eq!(finding_ids(&got), named_ids(warnings));
            assert_eq!(finding_ids(&got_overridden), named_ids(overridden));
        }
        Verdict::Block { .. } => panic!("expected a pass, got {verdict:?}"),
    }
}

/// Asserts a block on these findings with no reason.
fn expect_block(verdict: Verdict, blocking: &[&Finding], overridden: &[&Finding]) {
    match verdict {
        Verdict::Block {
            blocking: got,
            overridden: got_overridden,
            reason,
        } => {
            assert_eq!(finding_ids(&got), named_ids(blocking));
            assert_eq!(finding_ids(&got_overridden), named_ids(overridden));
            assert_eq!(reason, None);
        }
        Verdict::Pass { .. } => panic!("expected a block, got {verdict:?}"),
    }
}

/// Asserts a block that a reason decides, with no findings.
fn expect_reason(verdict: Verdict, expected: &str) {
    match verdict {
        Verdict::Block {
            blocking,
            overridden,
            reason,
        } => {
            assert_eq!(blocking, Vec::new());
            assert_eq!(overridden, Vec::new());
            assert_eq!(reason.as_deref(), Some(expected));
        }
        Verdict::Pass { .. } => panic!("expected a block, got {verdict:?}"),
    }
}

/// Proves every row's inputs give the row's verdict.
///
/// Covers: rust-agents/verdicts-by-rule
#[test]
fn verdicts_by_rule() {
    finished_with_no_findings();
    finished_with_an_anchored_error();
    warning_passes_when_errors_block();
    warning_blocks_at_the_warning_threshold();
    unanchored_error_passes_as_a_warning();
    overridden_error_passes();
    one_override_leaves_the_other_error_blocking();
    unreadable_findings_block();
    a_crash_blocks();
    a_timeout_blocks();
    an_error_blocks_at_the_warning_threshold();
    an_unanchored_error_blocks_at_the_warning_threshold();
    an_overridden_warning_still_lists_as_overridden();
    a_crash_ignores_readable_findings_and_overrides();
}

/// Proves a finished gate with no findings passes with no warnings.
fn finished_with_no_findings() {
    let verdict = gate_verdict(GateExit::Finished, Ok(Vec::new()), &[], Severity::Error);
    expect_pass(verdict, &[], &[]);
}

/// Proves one anchored error blocks.
fn finished_with_an_anchored_error() {
    let error = file_finding("error", "src/a.rs", 3, "broken");
    let verdict = gate_verdict(
        GateExit::Finished,
        Ok(vec![error.clone()]),
        &[],
        Severity::Error,
    );
    expect_block(verdict, &[&error], &[]);
}

/// Proves a warning passes when only errors block.
fn warning_passes_when_errors_block() {
    let warning = requirement_finding("warning", "vague");
    let verdict = gate_verdict(
        GateExit::Finished,
        Ok(vec![warning.clone()]),
        &[],
        Severity::Error,
    );
    expect_pass(verdict, &[&warning], &[]);
}

/// Proves a warning blocks when warnings are the blocking severity.
fn warning_blocks_at_the_warning_threshold() {
    let warning = requirement_finding("warning", "vague");
    let verdict = gate_verdict(
        GateExit::Finished,
        Ok(vec![warning.clone()]),
        &[],
        Severity::Warning,
    );
    expect_block(verdict, &[&warning], &[]);
}

/// Proves an unanchored error passes as a warning at the error threshold.
fn unanchored_error_passes_as_a_warning() {
    let error = loose_finding("error", "slow");
    let verdict = gate_verdict(
        GateExit::Finished,
        Ok(vec![error.clone()]),
        &[],
        Severity::Error,
    );
    expect_pass(verdict, &[&error], &[]);
}

/// Proves an overridden error passes and is listed as overridden.
fn overridden_error_passes() {
    let error = file_finding("error", "src/a.rs", 3, "broken");
    let overrides = [override_of(&error)];
    let verdict = gate_verdict(
        GateExit::Finished,
        Ok(vec![error.clone()]),
        &overrides,
        Severity::Error,
    );
    expect_pass(verdict, &[], &[&error]);
}

/// Proves overriding the first error leaves the second one blocking.
fn one_override_leaves_the_other_error_blocking() {
    let first = file_finding("error", "src/a.rs", 3, "first");
    let second = file_finding("error", "src/b.rs", 4, "second");
    let overrides = [override_of(&first)];
    let verdict = gate_verdict(
        GateExit::Finished,
        Ok(vec![first.clone(), second.clone()]),
        &overrides,
        Severity::Error,
    );
    expect_block(verdict, &[&second], &[&first]);
}

/// Proves unreadable findings block with the error's display.
fn unreadable_findings_block() {
    let verdict = gate_verdict(
        GateExit::Finished,
        Err(FindingsError::NotJson),
        &[],
        Severity::Error,
    );
    expect_reason(verdict, "findings unreadable: not JSON");
}

/// Proves a crash blocks with its exit code whatever the findings.
fn a_crash_blocks() {
    let verdict = gate_verdict(GateExit::Crashed(2), Ok(Vec::new()), &[], Severity::Error);
    expect_reason(verdict, "agent exited 2");
}

/// Proves a timeout blocks whatever the findings.
fn a_timeout_blocks() {
    let warning = file_finding("warning", "src/a.rs", 3, "vague");
    let verdict = gate_verdict(GateExit::TimedOut, Ok(vec![warning]), &[], Severity::Error);
    expect_reason(verdict, "agent timed out");
}

/// Proves an anchored error blocks at the warning threshold too.
fn an_error_blocks_at_the_warning_threshold() {
    let error = file_finding("error", "src/a.rs", 3, "broken");
    let verdict = gate_verdict(
        GateExit::Finished,
        Ok(vec![error.clone()]),
        &[],
        Severity::Warning,
    );
    expect_block(verdict, &[&error], &[]);
}

/// Proves an unanchored error counts as a warning that blocks there.
fn an_unanchored_error_blocks_at_the_warning_threshold() {
    let error = loose_finding("error", "slow");
    let verdict = gate_verdict(
        GateExit::Finished,
        Ok(vec![error.clone()]),
        &[],
        Severity::Warning,
    );
    expect_block(verdict, &[&error], &[]);
}

/// Proves an overridden warning is listed as overridden, not as a warning.
fn an_overridden_warning_still_lists_as_overridden() {
    let warning = file_finding("warning", "src/a.rs", 3, "vague");
    let overrides = [override_of(&warning)];
    let verdict = gate_verdict(
        GateExit::Finished,
        Ok(vec![warning.clone()]),
        &overrides,
        Severity::Warning,
    );
    expect_pass(verdict, &[], &[&warning]);
}

/// Proves a crash blocks before findings or overrides are considered.
fn a_crash_ignores_readable_findings_and_overrides() {
    let error = file_finding("error", "src/a.rs", 3, "broken");
    let overrides = [override_of(&error)];
    let verdict = gate_verdict(
        GateExit::Crashed(7),
        Ok(vec![error]),
        &overrides,
        Severity::Error,
    );
    expect_reason(verdict, "agent exited 7");
}
