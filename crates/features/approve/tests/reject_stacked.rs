//! Proves stacked rejections against the goldens TypeScript's built `dist` printed.

mod support;
mod worktree_support;

use std::fs;
use std::path::Path;

use osq_core::FeatureError;
use support::run_args;
use worktree_support::{Repo, approve, build};

/// The fixture change both drafts copy.
const ALPHA: &str = "001-alpha-twice";
/// The change approved into its worktree.
const ORDERS: &str = "001-orders";
/// The change stacked on it.
const TOTALS: &str = "002-totals";

/// One row of "Stacked rejections equal TypeScript".
struct Case {
    /// The row's name, which names its golden and scratch folder.
    name: &'static str,
    /// Whether the stacked copy holds `.run/regressed/change.md`.
    regressed: bool,
    /// Whether the stacked copy holds `.run/running/1.pid`.
    running: bool,
}

/// Every row of "Stacked rejections equal TypeScript", in table order.
const CASES: &[Case] = &[
    Case {
        name: "halted-002",
        regressed: true,
        running: false,
    },
    Case {
        name: "healthy-002",
        regressed: false,
        running: false,
    },
    Case {
        name: "running-002",
        regressed: true,
        running: true,
    },
];

/// Proves every row of "Stacked rejections equal TypeScript".
///
/// Covers: rust-approve/stacked-rejections-equal-typescript
#[test]
fn stacked_rejections_equal_typescript() {
    for case in CASES {
        let repo = repository(case.name);
        approve(&repo.path, &["1"]).expect("the first change is approved");
        approve(&repo.path, &["2"]).expect("the second change is stacked");
        markers(&repo, case);
        let result = run_args(&repo.path, "reject", &["002", "--reason", "bad plan"])
            .map(|output| output.text);
        assert_eq!(
            format!("{}\n", render(&repo, &result)),
            golden(case.name),
            "{}: golden text",
            case.name
        );
    }
}

/// Builds the scratch repository one case rejects in.
fn repository(name: &str) -> Repo {
    let repo = build(name, &[]);
    let changes = repo.path.join("openspec/changes");
    let alpha = changes.join(ALPHA);
    copy_tree(&alpha, &changes.join(ORDERS));
    copy_tree(&alpha, &changes.join(TOTALS));
    fs::remove_dir_all(&alpha).expect("the alpha draft is removed");
    fs::remove_dir_all(changes.join("002-gamma")).expect("the gamma change is removed");
    repo
}

/// Writes the case's kept and failure markers into the stacked copy.
fn markers(repo: &Repo, case: &Case) {
    let copy = repo
        .root
        .join("worktrees/repo/.stacked")
        .join(TOTALS)
        .join("openspec/changes")
        .join(TOTALS);
    write(&copy.join(".run/manifest.json"), "{}\n");
    write(&copy.join(".run/plan.jsonl"), "");
    if case.regressed {
        write(
            &copy.join(".run/regressed/change.md"),
            "reason: verify_red\n",
        );
    }
    if case.running {
        write(&copy.join(".run/running/1.pid"), "1\n");
    }
}

/// The golden text for `name`.
fn golden(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/reject-stacked-golden")
        .join(format!("{name}.txt"));
    fs::read_to_string(path).expect("the golden reads")
}

/// Renders one rejection as the golden script writes it, with `<base>` put back.
fn render(repo: &Repo, result: &Result<String, FeatureError>) -> String {
    let stacked = repo.root.join("worktrees/repo/.stacked").join(TOTALS);
    let text = [
        outcome(result),
        "checkout:".to_owned(),
        checkout(&repo.path),
        format!(
            "stacked: {}",
            if stacked.exists() {
                "present"
            } else {
                "absent"
            }
        ),
    ]
    .join("\n");
    text.replace(&repo.root.display().to_string(), "<base>")
}

/// The outcome section of a run, as the golden script writes it.
fn outcome(result: &Result<String, FeatureError>) -> String {
    match result {
        Ok(output) => format!("out:\n{}", output.trim_end_matches('\n')),
        Err(error) => {
            let text = error.to_string();
            let message = text.strip_prefix("reject failed: ").unwrap_or(&text);
            format!("error:\n{message}")
        }
    }
}

/// Every file under the checkout's `openspec/changes/`, as the golden script writes them.
fn checkout(repo: &Path) -> String {
    let base = repo;
    let mut files = Vec::new();
    files_under(base, &repo.join("openspec/changes"), &mut files);
    files.sort();
    let mut lines = Vec::new();
    for relative in files {
        let text = fs::read_to_string(base.join(&relative)).expect("a change file is text");
        lines.push(format!("--- {relative}"));
        if let Some(stripped) = text.strip_suffix('\n') {
            lines.push(stripped.to_owned());
        } else {
            lines.push(format!("{text}\n(no newline)"));
        }
    }
    lines.join("\n")
}

/// Adds every file under `dir` to `files`, relative to `base`.
fn files_under(base: &Path, dir: &Path, files: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            files_under(base, &path, files);
        } else {
            let relative = path
                .strip_prefix(base)
                .expect("the file sits under the base folder")
                .to_string_lossy()
                .replace('\\', "/");
            files.push(relative);
        }
    }
}

/// Writes a file, creating its parent folders.
fn write(path: &Path, text: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("the parent folder is created");
    }
    fs::write(path, text).expect("the file is written");
}

/// Copies a folder tree, dot folders and files included.
fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).expect("the target folder is created");
    for entry in fs::read_dir(from).expect("the source folder is read") {
        let entry = entry.expect("the folder entry is read");
        let target = to.join(entry.file_name());
        if entry.file_type().expect("the entry type is read").is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).expect("the file is copied");
        }
    }
}
