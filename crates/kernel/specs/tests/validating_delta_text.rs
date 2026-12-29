//! Validation tests for delta spec text that archiving leaves out.

use osq_kernel_specs::{FindingCode, SpecFinding, validate_delta};

/// A valid requirement block named `A`.
const A: &str =
    "### Requirement: A\nThe system SHALL a.\n\n#### Scenario: S\n- **WHEN** a\n- **THEN** b\n";

/// Checks that findings are exactly text-outside-requirement at `lines`.
fn assert_only_lost(findings: &[SpecFinding], lines: &[usize]) {
    assert_eq!(lines.len(), findings.len(), "count: {findings:?}");
    for (finding, line) in findings.iter().zip(lines) {
        assert_eq!(
            FindingCode::TextOutsideRequirement,
            finding.code,
            "code of {finding:?}"
        );
        assert_eq!(*line, finding.line, "line of {finding:?}");
        assert_eq!(None, finding.requirement, "requirement of {finding:?}");
        assert!(!finding.message.is_empty(), "message of {finding:?}");
        assert_eq!(finding.code.fix(), finding.fix, "fix of {finding:?}");
    }
}

/// Covers: rust-specs/text-that-archiving-drops
#[test]
fn text_that_archiving_drops() {
    let cases: Vec<(String, Vec<usize>)> = vec![
        (format!("# Title\n\n## ADDED Requirements\n\n{A}"), vec![]),
        (
            format!("# Title\nLost.\nMore.\n\n## ADDED Requirements\n{A}"),
            vec![2],
        ),
        (format!("## added requirements\nLost.\n{A}"), vec![2]),
        (
            format!("## MODIFIED Requirements\n<!-- Lost. -->\n{A}"),
            vec![2],
        ),
        (format!("## ADDED Requirements\n### Notes\n{A}"), vec![2]),
        (
            format!("## ADDED Requirements\n```\n# Lost\n```\n{A}"),
            vec![2],
        ),
        (
            format!("```\n# Lost\n```\n## ADDED Requirements\n{A}"),
            vec![1],
        ),
        (
            format!(
                "## Purpose\nKept.\n\n## REMOVED Requirements\nWhy.\n\
                 - `### Requirement: B`\n\n## ADDED Requirements\n{A}"
            ),
            vec![],
        ),
        (
            format!(
                "## ADDED Requirements\n{A}\nStill the block.\n\n## RENAMED Requirements\n\
                 Why.\n- FROM: `### Requirement: B`\n- TO: `### Requirement: C`\n"
            ),
            vec![],
        ),
    ];
    for (text, lines) in &cases {
        let findings = validate_delta("cap.md", text);
        assert_only_lost(&findings, lines);
    }
}

/// Covers: rust-specs/text-that-archiving-drops
#[test]
fn other_headings_and_fences_in_an_operation_section() {
    let title = format!("## ADDED Requirements\n# Lost\n{A}");
    assert_only_lost(&validate_delta("cap.md", &title), &[2]);

    let fenced_heading =
        format!("## ADDED Requirements\nLost.\n~~~\n## ADDED Requirements\n~~~\nMore.\n{A}");
    assert_only_lost(&validate_delta("cap.md", &fenced_heading), &[2]);

    let header_ends_place = format!("## ADDED Requirements\n{A}Still the block.\n");
    assert_only_lost(&validate_delta("cap.md", &header_ends_place), &[]);
}

/// Covers: rust-specs/delta-spec-findings
#[test]
fn lost_text_alone_comes_after_missing_sections() {
    let findings = validate_delta("cap.md", "Lost.\n");
    assert_eq!(2, findings.len(), "findings: {findings:?}");
    assert_eq!(FindingCode::MissingDeltaSections, findings[0].code);
    assert_eq!(1, findings[0].line);
    assert_eq!(FindingCode::TextOutsideRequirement, findings[1].code);
    assert_eq!(1, findings[1].line);
}
