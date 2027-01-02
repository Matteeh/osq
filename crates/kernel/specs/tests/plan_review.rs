//! Plan review tests: how much review a plan needs, and why.

use osq_core::NoticeLimits;
use osq_kernel_specs::{PlanReview, ReviewLevel, read_plan_review};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// The files of one change, by their path in its folder.
type Files = Vec<(&'static str, String)>;

/// A fresh scratch project with the living parts `alpha` and `beta`.
fn scratch(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("plan-review")
        .join(name);
    let _ = fs::remove_dir_all(&root);
    for part in ["alpha", "beta"] {
        write(
            &root,
            &format!("openspec/specs/{part}/spec.md"),
            "# Part\n\n## Purpose\n\nPart.\n\n## Requirements\n",
        );
    }
    for file in ["many/a.ts", "many/b.ts", "many/c.ts"] {
        write(&root, file, "// file\n");
    }
    root
}

/// Writes `text` at `relative` under `root`, creating parent folders.
fn write(root: &Path, relative: &str, text: &str) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().expect("a parent")).expect("parent folder");
    fs::write(path, text).expect("written file");
}

/// A task with one scope entry.
fn task(scope: &str) -> String {
    format!(
        "---\ntitle: Task\nverify: node verify.cjs\nscope:\n  - \"{scope}\"\n---\n## Acceptance\n\n- [ ] one\n"
    )
}

/// A delta of requirements under `operation`.
fn delta(operation: &str, names: &[&str]) -> String {
    let blocks: String = names
        .iter()
        .map(|name| match operation {
            "REMOVED" => format!("### Requirement: {name}\n"),
            "RENAMED" => {
                format!("- FROM: `### Requirement: {name}`\n- TO: `### Requirement: New {name}`\n")
            }
            _ => format!("### Requirement: {name}\nIt SHALL {name}.\n\n"),
        })
        .collect();
    format!("# part\n\n## {operation} Requirements\n\n{blocks}")
}

/// Reads the review of a change that holds `files`, with a plain task `1`.
fn review(
    name: &str,
    files: &Files,
    users: Option<&BTreeMap<String, usize>>,
) -> Option<PlanReview> {
    let root = scratch(name);
    let folder = root.join("openspec/changes/001-a");
    write(
        &folder,
        "proposal.md",
        "---\ntitle: A\nverify: node verify.cjs\n---\n\n## Decisions\n\nNone.\n",
    );
    write(&folder, "tasks/1.md", &task("src/one.ts"));
    for (path, text) in files {
        write(&folder, path, text);
    }
    let limits = NoticeLimits {
        max_resolved_files: 2,
        ..NoticeLimits::default()
    };
    read_plan_review(&root, &folder, &limits, users)
}

/// Nine parts use `alpha` and ten use `beta`.
fn users() -> BTreeMap<String, usize> {
    BTreeMap::from([("alpha".to_owned(), 9), ("beta".to_owned(), 10)])
}

/// The rows of "Plans and their review".
fn rows() -> Vec<(Files, &'static str, Vec<&'static str>)> {
    let alpha = "specs/alpha/spec.md";
    let beta = "specs/beta/spec.md";
    vec![
        (vec![], "quick", vec!["Only 1 task, and no requirement changes"]),
        (
            vec![(alpha, delta("MODIFIED", &["one"]))],
            "quick",
            vec!["Only 1 task and 1 requirement"],
        ),
        (
            vec![
                ("tasks/2.md", task("src/two.ts")),
                (alpha, delta("RENAMED", &["one", "two"])),
                (beta, delta("ADDED", &["three"])),
            ],
            "quick",
            vec!["Only 2 tasks and 3 requirements"],
        ),
        (
            vec![
                ("tasks/2.md", task("src/two.ts")),
                ("tasks/3.md", task("src/three.ts")),
            ],
            "normal",
            vec!["Has 3 tasks"],
        ),
        (
            vec![(alpha, delta("ADDED", &["one", "two", "three", "four"]))],
            "normal",
            vec!["Writes 4 requirements"],
        ),
        (
            vec![("tasks/1.md", task("many/**"))],
            "normal",
            vec!["A task can change many files"],
        ),
        (
            vec![("tasks/1.md", task("ui/package.json"))],
            "normal",
            vec!["Can change the packages it uses"],
        ),
        (
            vec![(
                "specs/gamma/spec.md",
                delta("ADDED", &["one"]).replace("## ADDED", "## Purpose\n\nNew.\n\n## ADDED"),
            )],
            "normal",
            vec!["Adds a new part"],
        ),
        (
            vec![(beta, delta("MODIFIED", &["one"]))],
            "normal",
            vec!["Changes beta, which 10 parts use"],
        ),
        (
            vec![(beta, delta("RENAMED", &["one"]))],
            "normal",
            vec!["Changes beta, which 10 parts use"],
        ),
        (
            vec![("tasks/1.md", task("AGENTS.md"))],
            "careful",
            vec!["Can change the project's rules"],
        ),
        (
            vec![(
                "proposal.md",
                "---\ntitle: A\nverify: node verify.cjs\n---\n\n## Decisions\n\n- Departs from ADR 002: speed.\n"
                    .to_owned(),
            )],
            "careful",
            vec!["Goes against a decision"],
        ),
        (
            vec![
                (alpha, delta("REMOVED", &["one"])),
                (beta, delta("REMOVED", &["two"])),
            ],
            "careful",
            vec!["Removes 2 requirements", "Changes beta, which 10 parts use"],
        ),
    ]
}

/// Proves the level and the reasons of each row.
///
/// Covers: rust-specs/plans-and-their-review
#[test]
fn plans_and_their_review() {
    for (index, (files, level, reasons)) in rows().into_iter().enumerate() {
        let read = review(&format!("row-{index}"), &files, Some(&users())).expect("a review");
        assert_eq!(
            (read.level.as_str(), read.reasons),
            (
                level,
                reasons.iter().map(|text| (*text).to_owned()).collect()
            ),
            "row {index}"
        );
    }
}

/// Proves what is said without a plan, and when uses cannot be read.
///
/// Covers: rust-specs/plans-without-a-full-answer
#[test]
fn plans_without_a_full_answer() {
    assert_eq!(
        review(
            "no-plan",
            &vec![("tasks/1.md", "---\ntitle: [\n---\n".to_owned())],
            Some(&users())
        ),
        None
    );
    let unread = review("unread", &vec![], None).expect("a review");
    assert_eq!(unread.level, ReviewLevel::Normal);
    assert_eq!(
        unread.reasons,
        ["osq could not read which parts use each other"]
    );
}
