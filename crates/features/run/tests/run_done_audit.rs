//! Proves the done-task audit's writer labels and its recertification gate.

mod support;
mod worktree_support;

#[allow(
    dead_code,
    reason = "several test binaries include this module and each uses only some of its items"
)]
#[path = "../src/feature/audit/facts.rs"]
mod source_facts;

#[allow(
    dead_code,
    reason = "several test binaries include this module and each uses only some of its items"
)]
#[path = "../src/feature/audit/json.rs"]
mod source_json;

#[allow(
    dead_code,
    reason = "several test binaries include this module and each uses only some of its items"
)]
#[path = "../src/feature/audit/label.rs"]
mod label;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use osq_core::event::{
    Envelope, Event, RecertificationOutcome, RegressionReason, parse_event_line,
};
use osq_kernel_storage::{
    ChangeEntry, Location, ScopeFile, ScopeHash, read_done_scope, task_scope_hash,
    write_done_marker,
};

use label::{Later, attribute};
use support::FOLDER;
use worktree_support::Repo;

/// The change folder's path in the worktree.
const CHANGE: &str = "openspec/changes/001-a";

/// The task the audit runs while it checks the done ones.
const RUN: &str = "3";

/// A `synced` event in the change's stream.
const SYNCED: &str = "{\"type\":\"synced\",\"timestamp\":\"2026-01-01T00:00:00.000Z\",\"data\":{\"defaultBranch\":\"main\",\"commits\":1,\"duration\":1}}\n";

/// Asserts one attribution array holds exactly `path` credited to `writer`.
macro_rules! assert_attribution {
    ($value:expr, $path:expr, $writer:expr, $name:expr) => {{
        let items = $value.as_array().expect("the attribution array");
        assert_eq!(items.len(), 1, "{}: one attribution", $name);
        assert_eq!(
            items[0].get("path").and_then(|value| value.as_str()),
            Some($path),
            "{}: the attributed path",
            $name
        );
        assert_eq!(
            items[0].get("attribution").and_then(|value| value.as_str()),
            Some($writer),
            "{}: the writer",
            $name
        );
    }};
}

/// The edit one row makes after task 1's done marker is written.
#[derive(Clone, Copy)]
enum Edit {
    /// No edit; task 1's scope still matches.
    None,
    /// Write `src/a.txt` and a later done marker that records it.
    LaterTask,
    /// Write `src/a.txt` and a manual edit record that lists it.
    Manual,
    /// Make `src/keep.txt` equal the default branch's version.
    Sync,
    /// Write `src/a.txt` with no known writer.
    Unknown,
    /// Remove `src/a.txt` and record the missing file in a later marker.
    DeletedLaterTask,
}

/// What one row expects after `run` checks task 1.
#[derive(Clone, Copy)]
enum Outcome {
    /// Task 1 stays as it is and no recertification is written.
    Unchanged,
    /// Task 1 is recertified and task 3 runs.
    Done {
        /// The decorated differing path.
        path: &'static str,
        /// The writer label.
        writer: &'static str,
    },
    /// Task 1 regresses before task 3 starts.
    Failed {
        /// The decorated differing path.
        path: &'static str,
        /// The writer label.
        writer: &'static str,
        /// Whether task 1's verify passed.
        verification_passed: bool,
    },
}

/// One "Done task writers" row.
struct Row {
    /// The scratch repository's suffix.
    name: &'static str,
    /// The edit made after task 1's marker.
    edit: Edit,
    /// What the run does with task 1.
    outcome: Outcome,
}

/// Every "Done task writers" row, in the table's order.
const ROWS: [Row; 6] = [
    Row {
        name: "none",
        edit: Edit::None,
        outcome: Outcome::Unchanged,
    },
    Row {
        name: "later-task",
        edit: Edit::LaterTask,
        outcome: Outcome::Done {
            path: "src/a.txt (modified)",
            writer: "2",
        },
    },
    Row {
        name: "manual",
        edit: Edit::Manual,
        outcome: Outcome::Done {
            path: "src/a.txt (modified)",
            writer: "manual",
        },
    },
    Row {
        name: "sync",
        edit: Edit::Sync,
        outcome: Outcome::Done {
            path: "src/keep.txt (modified)",
            writer: "sync",
        },
    },
    Row {
        name: "unknown",
        edit: Edit::Unknown,
        outcome: Outcome::Failed {
            path: "src/a.txt (modified)",
            writer: "unknown",
            verification_passed: true,
        },
    },
    Row {
        name: "deleted-later",
        edit: Edit::DeletedLaterTask,
        outcome: Outcome::Failed {
            path: "src/a.txt (deleted)",
            writer: "2",
            verification_passed: false,
        },
    },
];

/// Proves every row of "Done task writers".
///
/// Covers: rust-run/done-task-writers
#[test]
fn done_task_writers() {
    for row in &ROWS {
        let repo = build(row.name);
        apply(&repo, row.edit);
        let marker = done_marker();
        let before = read(&repo, &marker);
        let result = run_task3(&repo);
        match row.outcome {
            Outcome::Unchanged => assert_unchanged(&repo, result, &before, row.name),
            Outcome::Done { path, writer } => assert_done(&repo, result, path, writer, row.name),
            Outcome::Failed {
                path,
                writer,
                verification_passed,
            } => assert_failed(&repo, result, path, writer, verification_passed, row.name),
        }
    }
}

/// Asserts a row leaves task 1 unchanged and writes no recertification.
fn assert_unchanged(repo: &Repo, result: Result<String, String>, before: &str, name: &str) {
    assert_eq!(
        result.expect("the row runs task 3"),
        format!("Task {RUN} of {FOLDER} done\n"),
        "{name}"
    );
    assert_eq!(
        read(repo, &done_marker()),
        before,
        "{name}: task 1's marker"
    );
    assert!(
        recertifications(repo).is_empty(),
        "{name}: no recertification"
    );
}

/// Asserts a row recertifies task 1 with `path` credited to `writer`.
fn assert_done(repo: &Repo, result: Result<String, String>, path: &str, writer: &str, name: &str) {
    assert_eq!(
        result.expect("the row recertifies task 1"),
        format!("Task {RUN} of {FOLDER} done\n"),
        "{name}"
    );
    let events = recertifications(repo);
    assert_eq!(events.len(), 1, "{name}: one recertification");
    let Event::Recertification(data) = &events[0].event else {
        panic!("{name}: expected a recertification");
    };
    assert_eq!(data.outcome, RecertificationOutcome::Passed, "{name}");
    assert_eq!(data.automatic, Some(true), "{name}");
    assert_eq!(data.command, "test -f src/a.txt", "{name}");
    assert_eq!(data.exit_code, 0, "{name}");
    assert!(!data.timed_out, "{name}");
    assert_eq!(data.differing_paths, vec![path.to_owned()], "{name}");
    assert_attribution!(&data.attribution, path, writer, name);
    let current = tree_scope(repo);
    let recorded = read_done_scope(&change(repo), "1").expect("task 1's marker reads");
    assert_eq!(recorded.scope_hash, current.hash, "{name}: the tree hash");
}

/// Asserts a row writes task 1's regression with `path` credited to `writer`.
fn assert_failed(
    repo: &Repo,
    result: Result<String, String>,
    path: &str,
    writer: &str,
    verification_passed: bool,
    name: &str,
) {
    assert_eq!(
        result.expect_err("the row regresses task 1"),
        "run failed: task 1 of 001-a regressed (scope_regression)",
        "{name}"
    );
    let marker = read(repo, &regressed_marker(repo, "1"));
    assert!(
        marker.starts_with("---\nreason: scope_regression\n"),
        "{name}: the marker: {marker}"
    );
    assert!(marker.contains(&format!("- {path}")), "{name}");
    assert!(marker.contains("recorded_resolver: 2"), "{name}");
    assert!(marker.contains("current_resolver: 2"), "{name}");
    let events = regressions(repo);
    let Event::Regressed(data) = &events.last().expect("a regressed event").event else {
        panic!("{name}: expected a regressed event");
    };
    assert_eq!(
        data.reason,
        Some(RegressionReason::ScopeRegression),
        "{name}"
    );
    assert_eq!(
        data.verification_passed,
        Some(verification_passed),
        "{name}"
    );
    assert_attribution!(
        data.attribution.as_ref().expect("attribution"),
        path,
        writer,
        name
    );
    assert!(!started(repo, RUN), "{name}: task 3 never starts");
}

/// Proves "Active regression refuses" and writes nothing on the second run.
///
/// Covers: rust-run/active-regression-refuses
#[test]
fn active_regression_refuses() {
    let repo = build("active-regression");
    apply(&repo, Edit::Unknown);
    let first = run_task3(&repo).expect_err("the first run regresses");
    assert_eq!(
        first,
        "run failed: task 1 of 001-a regressed (scope_regression)"
    );
    let marker = read(&repo, &regressed_marker(&repo, "1"));
    let count = event_counts(&repo, "1");
    assert_eq!(
        count,
        (1, 1),
        "one verify and one regression before the retry"
    );
    let second = run_task3(&repo).expect_err("the second run refuses");
    assert_eq!(second, first, "the same ending");
    assert_eq!(
        read(&repo, &regressed_marker(&repo, "1")),
        marker,
        "the marker stays"
    );
    assert_eq!(event_counts(&repo, "1"), count, "the retry writes no event");
    assert!(!started(&repo, RUN), "task 3 never starts");
}

/// Proves the labelling is a pure function of the facts it receives.
///
/// Covers: rust-run/done-task-writers
#[test]
fn labels_are_a_pure_function() {
    let current = scope(&[
        ("src/a.txt", Some("sha256:b")),
        ("src/gone.txt", None),
        ("src/keep.txt", Some("sha256:keep")),
        ("src/other.txt", Some("sha256:other")),
    ]);
    let two = recorded(&[("src/a.txt", Some("sha256:b")), ("src/gone.txt", None)]);
    let three = recorded(&[("src/a.txt", Some("sha256:old"))]);
    let four = recorded(&[("src/a.txt", Some("sha256:b"))]);
    let elsewhere = recorded(&[("src/a.txt", Some("sha256:b"))]);
    let later = [
        Later {
            number: 2,
            scope: &[String::from("src/**")],
            files: &two,
        },
        Later {
            number: 3,
            scope: &[String::from("src/**")],
            files: &three,
        },
        Later {
            number: 4,
            scope: &[String::from("src/**")],
            files: &four,
        },
        Later {
            number: 5,
            scope: &[String::from("other/**")],
            files: &elsewhere,
        },
    ];
    let manual = BTreeSet::from([String::from("src/a.txt"), String::from("src/keep.txt")]);
    let sync = BTreeSet::from([String::from("src/a.txt"), String::from("src/keep.txt")]);
    assert_eq!(
        attribute(
            &[String::from("src/a.txt (modified)")],
            &later,
            &current,
            &manual,
            &sync
        ),
        vec![label::Attribution {
            path: String::from("src/a.txt (modified)"),
            attribution: String::from("4"),
        }],
        "the highest matching later task wins"
    );
    assert_eq!(
        attribute(
            &[String::from("src/keep.txt (modified)")],
            &later,
            &current,
            &manual,
            &sync
        ),
        vec![label::Attribution {
            path: String::from("src/keep.txt (modified)"),
            attribution: String::from("manual"),
        }],
        "manual wins over sync"
    );
    let no_later: [Later<'_>; 0] = [];
    assert_eq!(
        attribute(
            &[String::from("src/keep.txt (modified)")],
            &no_later,
            &current,
            &BTreeSet::new(),
            &sync
        ),
        vec![label::Attribution {
            path: String::from("src/keep.txt (modified)"),
            attribution: String::from("sync"),
        }],
        "sync when nothing else writes the path"
    );
    assert_eq!(
        attribute(
            &[String::from("src/other.txt (modified)")],
            &no_later,
            &current,
            &BTreeSet::new(),
            &BTreeSet::new()
        ),
        vec![label::Attribution {
            path: String::from("src/other.txt (modified)"),
            attribution: String::from("unknown"),
        }],
        "unknown without a writer"
    );
    assert_eq!(
        label::paths(&[String::from("src/a.txt (deleted)")]),
        vec![String::from("src/a.txt")],
        "the kind suffix is taken off"
    );
    assert_eq!(
        label::paths(&[String::from("src/a (b).txt")]),
        vec![String::from("src/a (b).txt")],
        "a path's own parentheses stay"
    );
}

/// Proves the JSON text escapes control characters and rounds durations.
#[test]
fn json_text_escapes_and_rounds() {
    assert_eq!(source_json::string("a"), "\"a\"");
    assert_eq!(source_json::string("a\"b"), "\"a\\\"b\"");
    assert_eq!(source_json::string("a\\b"), "\"a\\\\b\"");
    assert_eq!(source_json::string("a\nb"), "\"a\\nb\"");
    assert_eq!(source_json::string("a\rb"), "\"a\\rb\"");
    assert_eq!(source_json::string("a\tb"), "\"a\\tb\"");
    assert_eq!(source_json::string("a\u{1}b"), "\"a\\u0001b\"");
    assert_eq!(source_json::duration(Duration::ZERO), "0");
    assert_eq!(source_json::duration(Duration::from_millis(1000)), "1");
    assert_eq!(source_json::duration(Duration::from_millis(1200)), "1.2");
    assert_eq!(source_json::duration(Duration::from_millis(1234)), "1.23");
}

/// Proves sync facts need git on and a `synced` event.
#[test]
fn sync_facts_need_git_and_a_synced_event() {
    let repo = build("sync-facts");
    apply(&repo, Edit::Sync);
    let entry = ChangeEntry {
        folder: String::from(FOLDER),
        location: Location::Active,
        path: change(&repo),
    };
    let config = osq_kernel_config::Config::default();
    let paths = vec![String::from("src/keep.txt")];
    let synced = source_facts::sync_paths(&repo.worktree, &entry, &config, true, &paths)
        .expect("the synced path reads");
    assert_eq!(synced, BTreeSet::from([String::from("src/keep.txt")]));
    assert!(
        source_facts::sync_paths(&repo.worktree, &entry, &config, false, &paths)
            .expect("git off reads")
            .is_empty(),
        "git off never credits a sync"
    );
    fs::remove_file(
        repo.worktree
            .join(format!("{CHANGE}/.run/events/change.jsonl")),
    )
    .expect("the change stream is removed");
    assert!(
        source_facts::sync_paths(&repo.worktree, &entry, &config, true, &paths)
            .expect("an unsynced change reads")
            .is_empty(),
        "an unsynced change never credits a sync"
    );
}

/// Builds the "Done task writers" repository before its row's edit.
fn build(name: &str) -> Repo {
    let repo = worktree_support::build(&format!("done-audit-{name}"));
    let first = read(&repo, &format!("{CHANGE}/tasks/1.md"));
    let any = first.replace("verify_starts: red", "verify_starts: any");
    for task in ["2", "3"] {
        support::write(&repo.worktree, &format!("{CHANGE}/tasks/{task}.md"), &any);
    }
    support::write(&repo.worktree, "src/a.txt", "a\n");
    support::write_seal(&repo.worktree);
    commit(&repo, "setup");
    let hash = tree_scope(&repo);
    write_done_marker(&change(&repo), "1", &hash, "2026-01-01T00:00:00.000Z")
        .expect("task 1's marker is written");
    use_done_pi(&repo, name);
    repo
}

/// Makes one row's edit after task 1's done marker.
fn apply(repo: &Repo, edit: Edit) {
    match edit {
        Edit::None => {}
        Edit::LaterTask => {
            support::write(&repo.worktree, "src/a.txt", "b\n");
            commit(repo, "later edit");
            let hash = tree_scope(repo);
            write_done_marker(&change(repo), "2", &hash, "2026-01-02T00:00:00.000Z")
                .expect("task 2's marker is written");
        }
        Edit::Manual => {
            support::write(&repo.worktree, "src/a.txt", "b\n");
            support::write(
                &repo.worktree,
                "openspec/manual/0001-edit.md",
                "---\nkept_at: \"2026-01-01T00:00:00.000Z\"\npaths: [src/a.txt]\n---\nA manual edit.\n",
            );
            commit(repo, "manual edit");
        }
        Edit::Sync => {
            support::write(&repo.worktree, "src/keep.txt", "main\n");
            commit(repo, "worktree keep");
            support::write(&repo.checkout, "src/keep.txt", "main\n");
            worktree_support::git(&repo.checkout, &["add", "src/keep.txt"]);
            worktree_support::git(&repo.checkout, &["commit", "-q", "-m", "main keep"]);
            append(
                &repo.worktree,
                &format!("{CHANGE}/.run/events/change.jsonl"),
                SYNCED,
            );
        }
        Edit::Unknown => {
            support::write(&repo.worktree, "src/a.txt", "b\n");
            commit(repo, "unknown edit");
        }
        Edit::DeletedLaterTask => {
            fs::remove_file(repo.worktree.join("src/a.txt")).expect("the file is removed");
            commit(repo, "delete");
            let hash = tree_scope(repo);
            write_done_marker(&change(repo), "2", &hash, "2026-01-02T00:00:00.000Z")
                .expect("task 2's marker is written");
        }
    }
}

/// Writes a fake pi that records only task 3's result, then points the config at it.
fn use_done_pi(repo: &Repo, name: &str) {
    let dir = support::scratch(&format!("done-audit-pi-{name}"));
    let script = dir.join("run.sh");
    fs::write(
        &script,
        "#!/bin/sh\nmkdir -p openspec/changes/001-a/.run/results\nprintf '## Changed\\n\\nA file.\\n\\nTouched: src/a.txt\\n' > openspec/changes/001-a/.run/results/3.md\n",
    )
    .expect("the fake pi is written");
    let mut permissions = fs::metadata(&script)
        .expect("the script exists")
        .permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(&script, permissions).expect("the fake pi is executable");
    support::write(
        &repo.checkout,
        "osq.toml",
        format!(
            "[executor]\nharness = \"pi\"\nmodel = \"test-model\"\n\n[pi]\nbin = \"{}\"\n\n[vcs]\nenabled = true\nauthor = \"Osq Bot <bot@example.com>\"\n",
            script.display()
        ),
    );
}

/// Runs task 3 from the checkout and gives its text or failure.
fn run_task3(repo: &Repo) -> Result<String, String> {
    worktree_support::run(repo, &[FOLDER, RUN])
        .map(|output| output.text)
        .map_err(|error| error.to_string())
}

/// Commits every worktree change with `message`.
fn commit(repo: &Repo, message: &str) {
    worktree_support::git(&repo.worktree, &["add", "-A"]);
    worktree_support::git(&repo.worktree, &["commit", "-q", "-m", message]);
}

/// Appends `text` to a worktree file, creating its folders.
fn append(root: &Path, relative: &str, text: &str) {
    let path = root.join(relative);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("the file's folders are created");
    }
    let mut existing = fs::read_to_string(&path).unwrap_or_default();
    existing.push_str(text);
    fs::write(path, existing).expect("the file is written");
}

/// The change folder in the worktree.
fn change(repo: &Repo) -> PathBuf {
    repo.worktree.join(CHANGE)
}

/// Task 1's done marker path relative to the worktree.
fn done_marker() -> String {
    format!("{CHANGE}/.run/done/1")
}

/// A task's regressed marker path relative to the worktree.
fn regressed_marker(_repo: &Repo, task: &str) -> String {
    format!("{CHANGE}/.run/regressed/{task}.md")
}

/// Reads a worktree file.
fn read(repo: &Repo, relative: &str) -> String {
    support::read_text(&repo.worktree, relative)
}

/// The tree's current scope hash over task 1's scope.
fn tree_scope(repo: &Repo) -> ScopeHash {
    task_scope_hash(&repo.worktree, &[String::from("src/**")])
}

/// One task's parsed event envelopes.
fn events(repo: &Repo, task: &str) -> Vec<Envelope> {
    let path = repo
        .worktree
        .join(format!("{CHANGE}/.run/events/{task}.jsonl"));
    let text = fs::read_to_string(path).unwrap_or_default();
    text.lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| parse_event_line(line).expect("the event parses"))
        .collect()
}

/// Task 1's recertification events.
fn recertifications(repo: &Repo) -> Vec<Envelope> {
    events(repo, "1")
        .into_iter()
        .filter(|envelope| matches!(envelope.event, Event::Recertification(_)))
        .collect()
}

/// Task 1's regressed events.
fn regressions(repo: &Repo) -> Vec<Envelope> {
    events(repo, "1")
        .into_iter()
        .filter(|envelope| matches!(envelope.event, Event::Regressed(_)))
        .collect()
}

/// How many `verify_ran` and `regressed` events a task's stream holds.
fn event_counts(repo: &Repo, task: &str) -> (usize, usize) {
    let stream = events(repo, task);
    let verifies = stream
        .iter()
        .filter(|envelope| matches!(envelope.event, Event::VerifyRan(_)))
        .count();
    let regressions = stream
        .iter()
        .filter(|envelope| matches!(envelope.event, Event::Regressed(_)))
        .count();
    (verifies, regressions)
}

/// Whether a task's stream holds a `started` event.
fn started(repo: &Repo, task: &str) -> bool {
    events(repo, task)
        .iter()
        .any(|envelope| matches!(envelope.event, Event::Started(_)))
}

/// Builds a scope hash from path and hash pairs.
fn scope(files: &[(&str, Option<&str>)]) -> ScopeHash {
    ScopeHash {
        hash: String::from("sha256:current"),
        files: files
            .iter()
            .map(|(path, hash)| ScopeFile {
                path: (*path).to_owned(),
                hash: hash.map(str::to_owned),
            })
            .collect(),
    }
}

/// Builds a recorded file map from path and hash pairs.
fn recorded(files: &[(&str, Option<&str>)]) -> BTreeMap<String, Option<String>> {
    files
        .iter()
        .map(|(path, hash)| ((*path).to_owned(), hash.map(str::to_owned)))
        .collect()
}
