//! Proves the `Runs after:` line, `show --json` member and change document member.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use osq_core::{Call, Feature, Invocation};
use osq_feature_show::ShowFeature;
use serde_json::{Value, json};

/// The marker that says this test runs in its own home.
const HOME_MARKER: &str = "OSQ_SHOW_RUNS_AFTER_HOME";
/// The author and committer name every setup commit gets.
const NAME: &str = "osq";
/// The author and committer email every setup commit gets.
const EMAIL: &str = "osq@example.com";

/// One row of "A change that runs after another".
struct Row {
    /// The scratch folder name.
    name: &'static str,
    /// The row's case.
    case: Case,
    /// The expected text line, or none.
    line: Option<&'static str>,
    /// The expected `runsAfter` member, or none.
    member: Option<Value>,
}

/// The setups the scenario table names.
#[derive(Clone, Copy)]
enum Case {
    /// `002-b` is unapproved and writes `orders`.
    Overlap,
    /// `002-b` is unapproved, writes `billing` and depends on `001`.
    Declared,
    /// `002-b` is unapproved and writes `billing`.
    Nothing,
    /// `002-b` is approved with a matching overlap line.
    Approved,
    /// `002-b` is approved with an old overlap line.
    Reapproved,
    /// `002-b` is archived.
    Archived,
    /// `002-b` depends on `001` with git off.
    GitOff,
}

/// Every row of the scenario table.
fn rows() -> [Row; 7] {
    [
        Row {
            name: "overlap",
            case: Case::Overlap,
            line: Some("Runs after: 001-a (also writes orders)"),
            member: Some(json!([{"folder": "001-a", "capabilities": ["orders"]}])),
        },
        Row {
            name: "declared",
            case: Case::Declared,
            line: Some("Runs after: 001-a (depends_on)"),
            member: Some(json!([{"folder": "001-a", "capabilities": null}])),
        },
        Row {
            name: "nothing",
            case: Case::Nothing,
            line: None,
            member: None,
        },
        Row {
            name: "approved",
            case: Case::Approved,
            line: Some("Runs after: 001-a (also writes orders)"),
            member: Some(json!([{"folder": "001-a", "capabilities": ["orders"]}])),
        },
        Row {
            name: "reapproved",
            case: Case::Reapproved,
            line: Some("Runs after: 001-a (also writes orders; approved again since)"),
            member: Some(json!([{
                "folder": "001-a",
                "capabilities": ["orders"],
                "reapproved": true
            }])),
        },
        Row {
            name: "archived",
            case: Case::Archived,
            line: None,
            member: None,
        },
        Row {
            name: "git-off",
            case: Case::GitOff,
            line: None,
            member: None,
        },
    ]
}

/// Proves every row in the text, `show --json` and the change document.
///
/// Covers: rust-show/a-change-that-runs-after-another
#[test]
fn runs_after_rows() {
    let Some(_home) = with_home("runs_after_rows") else {
        return;
    };
    for row in rows() {
        let repo = repository(row.name, !matches!(row.case, Case::GitOff));
        build_row(&repo, row.case);
        check_all(&repo, row.line, row.member.as_ref());
    }
}

/// Proves several entries and capabilities join as TypeScript prints them.
///
/// Covers: rust-show/a-change-that-runs-after-another
#[test]
fn runs_after_lists_entries_and_capabilities() {
    let Some(_home) = with_home("runs_after_lists_entries_and_capabilities") else {
        return;
    };
    let repo = repository("multiple", true);
    add_change(
        &repo,
        "openspec/changes/001-a",
        "001-a",
        &proposal("A", "[]"),
        &["alpha", "beta"],
        Some("sealed\n"),
        None,
    );
    add_change(
        &repo,
        "openspec/changes/003-c",
        "003-c",
        &proposal("C", "[]"),
        &["alpha", "beta"],
        Some("sealed\n"),
        None,
    );
    add_change(
        &repo,
        "openspec/changes/002-b",
        "002-b",
        &proposal("B", "[]"),
        &[],
        Some("sealed\n"),
        Some("001-a sealed overlap alpha,beta\n003-c old overlap alpha,beta\n"),
    );
    check_all(
        &repo,
        Some(
            "Runs after: 001-a (also writes alpha, beta), 003-c (also writes alpha, beta; approved again since)",
        ),
        Some(&json!([
            {"folder": "001-a", "capabilities": ["alpha", "beta"]},
            {
                "folder": "003-c",
                "capabilities": ["alpha", "beta"],
                "reapproved": true
            }
        ])),
    );
}

/// Builds one row's change folders.
fn build_row(repo: &Path, case: Case) {
    add_change(
        repo,
        "openspec/changes/001-a",
        "001-a",
        &proposal("A", "[]"),
        &["orders"],
        Some("sealed\n"),
        None,
    );
    match case {
        Case::Overlap => add_change(
            repo,
            "openspec/changes/002-b",
            "002-b",
            &proposal("B", "[]"),
            &["orders"],
            None,
            None,
        ),
        Case::Declared | Case::GitOff => add_change(
            repo,
            "openspec/changes/002-b",
            "002-b",
            &proposal("B", "[\"001\"]"),
            &["billing"],
            None,
            None,
        ),
        Case::Nothing => add_change(
            repo,
            "openspec/changes/002-b",
            "002-b",
            &proposal("B", "[]"),
            &["billing"],
            None,
            None,
        ),
        Case::Approved => add_change(
            repo,
            "openspec/changes/002-b",
            "002-b",
            &proposal("B", "[]"),
            &[],
            Some("sealed\n"),
            Some("001-a sealed overlap orders\n"),
        ),
        Case::Reapproved => add_change(
            repo,
            "openspec/changes/002-b",
            "002-b",
            &proposal("B", "[]"),
            &[],
            Some("sealed\n"),
            Some("001-a old overlap orders\n"),
        ),
        Case::Archived => add_change(
            repo,
            "openspec/changes/archive/002-b",
            "002-b",
            &proposal("B", "[\"001\"]"),
            &["orders"],
            Some("sealed\n"),
            Some("001-a old overlap orders\n"),
        ),
    }
}

/// The proposal every scratch change writes.
fn proposal(title: &str, depends_on: &str) -> String {
    format!(
        "---\ntitle: {title}\nverify: \"true\"\ndepends_on: {depends_on}\nfeatures:\n  reads: []\n---\n## Goal\n\n{title}.\n"
    )
}

/// Writes one change folder with its capabilities, seal and stacked-on lines.
fn add_change(
    root: &Path,
    relative: &str,
    folder: &str,
    proposal_text: &str,
    capabilities: &[&str],
    approved: Option<&str>,
    stacked_on: Option<&str>,
) {
    let folder_path = root.join(relative);
    write(&folder_path.join("proposal.md"), proposal_text);
    for capability in capabilities {
        write(
            &folder_path.join("specs").join(capability).join("spec.md"),
            &format!("### Requirement: {folder}\nThe change works.\n"),
        );
    }
    if let Some(seal) = approved {
        write(&folder_path.join(".run/approved"), seal);
    }
    if let Some(lines) = stacked_on {
        write(&folder_path.join(".run/stacked-on"), lines);
    }
}

/// Checks the text, `show --json` and the change document of `002-b`.
fn check_all(root: &Path, line: Option<&str>, member: Option<&Value>) {
    let text = run_show(root, &["2"]);
    assert_eq!(text_runs_after(&text), line, "text line differs");

    let json_text = run_show(root, &["2", "--json"]);
    let json_document: Value = serde_json::from_str(&json_text).expect("the JSON parses");
    assert_eq!(
        json_document.get("runsAfter"),
        member,
        "show --json differs"
    );

    let change = ShowFeature
        .call(&Call::new(root, "change", json!({ "change": "2" })))
        .expect("the change is shown")
        .document;
    assert_eq!(change.get("runsAfter"), member, "change document differs");
}

/// The `Runs after:` line right after `Depends on:`, or none.
fn text_runs_after(text: &str) -> Option<&str> {
    let lines: Vec<&str> = text.lines().collect();
    let index = lines
        .iter()
        .position(|line| line.starts_with("Depends on:"))
        .expect("the text has a Depends on line");
    let next = lines.get(index + 1).copied().unwrap_or("");
    if next.starts_with("Runs after:") {
        return Some(next);
    }
    assert!(
        !lines.iter().any(|line| line.starts_with("Runs after:")),
        "a Runs after line appears away from Depends on: {text}"
    );
    None
}

/// Runs show with the given arguments and gives its output text.
fn run_show(root: &Path, args: &[&str]) -> String {
    let args = args.iter().map(|arg| (*arg).to_owned()).collect();
    ShowFeature
        .run(&Invocation::new(root, "show", args))
        .expect("show runs")
        .text
}

/// Runs this test in a child whose `HOME` is a fresh scratch folder.
fn with_home(test: &str) -> Option<PathBuf> {
    if let Some(home) = std::env::var_os(HOME_MARKER) {
        return Some(PathBuf::from(home));
    }
    let home = scratch(test, "home");
    let status = Command::new(std::env::current_exe().expect("the test binary is known"))
        .args(["--exact", test, "--nocapture"])
        .env(HOME_MARKER, &home)
        .env("HOME", &home)
        .status()
        .expect("the child starts");
    assert!(status.success(), "the isolated-home child fails");
    None
}

/// Creates a fresh checkout, starting git when the row needs it.
fn repository(row: &str, git: bool) -> PathBuf {
    let base = scratch("runs_after_rows", row);
    let root = base.join("checkout");
    fs::create_dir_all(&root).expect("the checkout folder is created");
    if git {
        write(
            &root.join("osq.toml"),
            "[vcs]\nenabled = true\nauthor = \"osq <osq@example.com>\"\n",
        );
        write(&root.join("README.md"), "repo\n");
        run_git(&root, &base, &["init", "-q", "-b", "main"]);
        run_git(&root, &base, &["config", "commit.gpgSign", "false"]);
        run_git(&root, &base, &["add", "-A"]);
        run_git(&root, &base, &["commit", "-q", "-m", "base"]);
    } else {
        write(&root.join("osq.toml"), "[vcs]\nenabled = false\n");
    }
    fs::canonicalize(root).expect("the checkout resolves")
}

/// Runs git in `dir` with isolated settings and the fixed identity.
fn run_git(dir: &Path, ceiling: &Path, args: &[&str]) {
    let mut command = Command::new("git");
    command.args(args).current_dir(dir);
    command
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CEILING_DIRECTORIES", ceiling)
        .env("GIT_CONFIG_COUNT", "1")
        .env("GIT_CONFIG_KEY_0", "maintenance.auto")
        .env("GIT_CONFIG_VALUE_0", "false")
        .env("GIT_AUTHOR_NAME", NAME)
        .env("GIT_AUTHOR_EMAIL", EMAIL)
        .env("GIT_COMMITTER_NAME", NAME)
        .env("GIT_COMMITTER_EMAIL", EMAIL);
    let output = command.output().expect("git starts");
    assert!(
        output.status.success(),
        "git {} failed in {}: {}",
        args.join(" "),
        dir.display(),
        String::from_utf8_lossy(&output.stderr)
    );
}

/// A fresh scratch folder under one test and row name.
fn scratch(test: &str, row: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("show_runs_after")
        .join(test)
        .join(row);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("the scratch folder is created");
    fs::canonicalize(root).expect("the scratch folder resolves")
}

/// Writes a file, creating its parent folders.
fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("the file has a parent"))
        .expect("the parent folders are created");
    fs::write(path, text).expect("the file is written");
}
