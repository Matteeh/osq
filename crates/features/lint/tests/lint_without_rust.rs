//! Proves lint checks a project with no Rust.

mod support;

use osq_core::FeatureError;
use support::{run, scratch, write};

/// The change's proposal.
const PROPOSAL: &str =
    "---\ntitle: Greet\nverify: node verify.cjs\n---\n## Goal\n\nGreet.\n\n## Surface\n\nNone\n";

/// The change's task.
const TASK: &str = "---\ntitle: Greet\nverify: node verify.cjs\nscope:\n  - src/greet.ts\n---\n## Acceptance\n\n- [ ] Greet.\n";

/// The change's delta spec.
const DELTA: &str = "## ADDED Requirements\n\n### Requirement: Greeting\nThe system SHALL greet.\n\n#### Scenario: Greets\n- **WHEN** greeted\n- **THEN** greeting\n";

/// The delta spec's path from the root.
const DELTA_PATH: &str = "openspec/changes/001-a/specs/greet/spec.md";

/// Writes the project of the scenario, with `delta` as its delta spec.
fn project(delta: &str) -> std::path::PathBuf {
    let root = scratch("lint_without_rust");
    write(&root, "osq.toml", "");
    write(&root, "package.json", "{}\n");
    write(&root, "verify.cjs", "");
    write(&root, "openspec/changes/001-a/proposal.md", PROPOSAL);
    write(&root, "openspec/changes/001-a/tasks.md", "# Tasks\n");
    write(&root, "openspec/changes/001-a/tasks/1.md", TASK);
    write(&root, DELTA_PATH, delta);
    root
}

/// Proves lint checks a project with only TypeScript.
///
/// Covers: rust-lint/a-project-with-only-typescript
#[test]
fn a_project_with_only_typescript() {
    let root = project(DELTA);
    let output = run(&root, "1").expect("the change is valid");
    assert_eq!(output.text, "001-a: valid\n");

    let root = project(&DELTA.replace("The system SHALL greet.\n", "\n"));
    let error = run(&root, "1").expect_err("the change is invalid");
    let FeatureError::Failed {
        command, message, ..
    } = error
    else {
        panic!("expected a failed error, got {error:?}");
    };
    assert_eq!(command, "lint");
    let findings: Vec<&str> = message.lines().skip(1).collect();
    assert!(!findings.is_empty(), "at least one finding");
    for finding in findings {
        assert!(finding.contains(DELTA_PATH), "{finding} names the delta");
    }
}
