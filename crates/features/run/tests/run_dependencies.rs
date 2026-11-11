//! Proves the dependency gate's outcome rows and its new-manifest baseline.

mod support;

use std::fs;
use std::path::{Path, PathBuf};

use osq_core::event::{Event, parse_event_line};

use support::{FOLDER, TASK};

/// One row of "Dependency outcomes".
struct Row {
    /// The ADR's `status`.
    status: &'static str,
    /// The files the fake pi copies over the project.
    writes: &'static [(&'static str, &'static str)],
    /// The dead reason, or none when the task is done.
    reason: Option<&'static str>,
    /// The `added` pairs, in event order.
    added: &'static [(&'static str, &'static str)],
    /// The dead marker after its frontmatter, empty when the task is done.
    body: &'static str,
}

/// Every "Dependency outcomes" row, in table order.
const ROWS: &[Row] = &[
    Row {
        status: "accepted",
        writes: &[],
        reason: None,
        added: &[],
        body: "",
    },
    Row {
        status: "accepted",
        writes: &[(
            "src/package.json",
            "{\"dependencies\":{\"left\":\"1\",\"chokidar\":\"4\"}}",
        )],
        reason: None,
        added: &[("src/package.json", "chokidar")],
        body: "",
    },
    Row {
        status: "accepted",
        writes: &[(
            "src/package.json",
            "{\"dependencies\":{\"left\":\"1\"},\"devDependencies\":{\"vue\":\"3\",\"axios\":\"1\"}}",
        )],
        reason: Some("denied_dependency"),
        added: &[("src/package.json", "axios"), ("src/package.json", "vue")],
        body: "The task added packages an accepted ADR denies:\n- vue in src/package.json: ADR 009: No Vue.\n",
    },
    Row {
        status: "accepted",
        writes: &[(
            "src/Cargo.toml",
            "[dependencies]\nserde = \"1\"\ntokio = \"1\"\n",
        )],
        reason: Some("denied_dependency"),
        added: &[("src/Cargo.toml", "tokio")],
        body: "The task added packages an accepted ADR denies:\n- tokio in src/Cargo.toml: ADR 009: No Vue.\n",
    },
    Row {
        status: "accepted",
        writes: &[(
            "src/Cargo.toml",
            "[dependencies]\nserde = \"1\"\nrt = { package = \"tokio\", version = \"1\" }\n",
        )],
        reason: Some("denied_dependency"),
        added: &[("src/Cargo.toml", "tokio")],
        body: "The task added packages an accepted ADR denies:\n- tokio in src/Cargo.toml: ADR 009: No Vue.\n",
    },
    Row {
        status: "accepted",
        writes: &[
            ("src/Cargo.toml", "[dependencies]\ntokio = \"1\"\n"),
            ("src/package.json", "{\"dependencies\":{\"vue\":\"3\"}}"),
        ],
        reason: Some("denied_dependency"),
        added: &[("src/Cargo.toml", "tokio"), ("src/package.json", "vue")],
        body: "The task added packages an accepted ADR denies:\n- tokio in src/Cargo.toml: ADR 009: No Vue.\n- vue in src/package.json: ADR 009: No Vue.\n",
    },
    Row {
        status: "superseded",
        writes: &[(
            "src/package.json",
            "{\"dependencies\":{\"left\":\"1\",\"vue\":\"3\"}}",
        )],
        reason: None,
        added: &[("src/package.json", "vue")],
        body: "",
    },
    Row {
        status: "accepted",
        writes: &[("src/package.json", "{\"dependencies\":{}}")],
        reason: None,
        added: &[],
        body: "",
    },
    Row {
        status: "accepted",
        writes: &[("src/package.json", "{\"devDependencies\":{\"left\":\"1\"}}")],
        reason: None,
        added: &[],
        body: "",
    },
    Row {
        status: "accepted",
        writes: &[("src/package.json", "not json")],
        reason: None,
        added: &[],
        body: "",
    },
    Row {
        status: "accepted",
        writes: &[("src/Cargo.toml", "[dependencies\n")],
        reason: Some("denied_dependency"),
        added: &[],
        body: "osq cannot read the dependency tables of these manifests:\n- src/Cargo.toml: line 1: cannot read this TOML\n",
    },
    Row {
        status: "superseded",
        writes: &[("src/Cargo.toml", "[dependencies\n")],
        reason: None,
        added: &[],
        body: "",
    },
];

/// The fake pi's executable path, made absolute for `pi.bin`.
fn deps_pi() -> String {
    support::fixture("deps-pi")
        .join("run.sh")
        .to_string_lossy()
        .into_owned()
}

/// The ADR text for one `status`.
fn adr(status: &str) -> String {
    format!(
        "---\nstatus: {status}\napplies_to: all\nrule: No Vue.\ndenies:\n  - vue\n  - tokio\n---\n# 009. No Vue\n"
    )
}

/// Writes the config and seal every dependency repository needs.
fn configure(root: &Path) {
    support::write(
        root,
        "osq.toml",
        format!(
            "[executor]\nharness = \"pi\"\n\n[pi]\nbin = \"{}\"\n",
            deps_pi()
        ),
    );
    support::write_seal(root);
}

/// A fresh committed repository with both baseline manifests and one ADR.
fn repo(name: &str, status: &str) -> PathBuf {
    let root = support::scratch(name);
    support::copy_tree(&support::fixture("run-project"), &root);
    support::write(
        &root,
        "src/package.json",
        "{\"dependencies\":{\"left\":\"1\"}}",
    );
    support::write(&root, "src/Cargo.toml", "[dependencies]\nserde = \"1\"\n");
    support::write(&root, "decisions/009-no-vue.md", adr(status));
    support::git(&root, &["init", "-q"]);
    support::git(&root, &["add", "-A"]);
    support::git(&root, &["commit", "-q", "-m", "fixture"]);
    configure(&root);
    root
}

/// A fresh committed repository whose first commit has no `src/Cargo.toml`.
fn new_manifest_repo(name: &str) -> PathBuf {
    let root = support::scratch(name);
    support::copy_tree(&support::fixture("run-project"), &root);
    support::remove(&root, "src/Cargo.toml");
    support::write(
        &root,
        "src/package.json",
        "{\"dependencies\":{\"left\":\"1\"}}",
    );
    support::write(&root, "decisions/009-no-vue.md", adr("accepted"));
    support::git(&root, &["init", "-q"]);
    support::git(&root, &["add", "-A"]);
    support::git(&root, &["commit", "-q", "-m", "fixture"]);
    configure(&root);
    root
}

/// The folder beside the project the fake pi copies over it.
fn writes_folder(root: &Path) -> PathBuf {
    PathBuf::from(format!("{}.writes", root.display()))
}

/// Replaces the fake pi's write folder with `files`, keeping their paths.
fn write_writes(root: &Path, files: &[(&str, &str)]) {
    let writes = writes_folder(root);
    let _ = fs::remove_dir_all(&writes);
    if files.is_empty() {
        return;
    }
    fs::create_dir_all(&writes).expect("the write folder is created");
    for (path, text) in files {
        support::write(&writes, path, text);
    }
}

/// The task's event envelopes.
fn events(root: &Path) -> Vec<Event> {
    support::read_text(
        root,
        &format!("openspec/changes/{FOLDER}/.run/events/{TASK}.jsonl"),
    )
    .lines()
    .filter(|line| !line.trim().is_empty())
    .map(|line| parse_event_line(line).expect("the event parses").event)
    .collect()
}

/// The `added` pairs of every `dependencies_added` event, in event order.
fn added_pairs(events: &[Event]) -> Vec<(String, String)> {
    events
        .iter()
        .filter_map(|event| match event {
            Event::DependenciesAdded(data) => Some(&data.added),
            _ => None,
        })
        .filter_map(serde_json::Value::as_array)
        .flatten()
        .filter_map(|pair| {
            let object = pair.as_object()?;
            Some((
                object.get("file")?.as_str()?.to_owned(),
                object.get("name")?.as_str()?.to_owned(),
            ))
        })
        .collect()
}

/// The dead marker of task 1.
fn marker(root: &Path) -> String {
    support::read_text(
        root,
        &format!("openspec/changes/{FOLDER}/.run/dead/{TASK}.md"),
    )
}

/// The row's expected `added` pairs as owned strings.
fn expected_added(row: &Row) -> Vec<(String, String)> {
    row.added
        .iter()
        .map(|(file, name)| ((*file).to_owned(), (*name).to_owned()))
        .collect()
}

/// Proves every "Dependency outcomes" row.
///
/// Covers: rust-run/dependency-outcomes
#[test]
fn dependency_outcomes() {
    for (index, row) in ROWS.iter().enumerate() {
        let root = repo(&format!("deps-{index}"), row.status);
        write_writes(&root, row.writes);
        let result = support::run(&root, &[FOLDER, TASK]);
        let events = events(&root);
        let added = added_pairs(&events);
        assert_eq!(added, expected_added(row), "row {index}");
        let dead = events
            .iter()
            .position(|event| matches!(event, Event::Dead(_)));
        if row.added.is_empty() {
            assert!(
                !events
                    .iter()
                    .any(|event| matches!(event, Event::DependenciesAdded(_))),
                "row {index}: no dependencies_added event"
            );
        } else {
            let dependency = events
                .iter()
                .position(|event| matches!(event, Event::DependenciesAdded(_)))
                .expect("the dependencies_added event");
            if let Some(dead) = dead {
                assert!(dependency < dead, "row {index}: the event precedes dead");
            }
        }
        if let Some(reason) = row.reason {
            assert_eq!(
                result.expect_err("the row dies").to_string(),
                format!("run failed: task {TASK} of {FOLDER} died: {reason}"),
                "row {index}"
            );
            assert_eq!(
                marker(&root),
                format!("---\nreason: {reason}\n---\n{}", row.body),
                "row {index}"
            );
        } else {
            assert_eq!(
                result.expect("the row is done").text,
                format!("Task {TASK} of {FOLDER} done\n"),
                "row {index}"
            );
            assert!(
                !support::exists(
                    &root,
                    &format!("openspec/changes/{FOLDER}/.run/dead/{TASK}.md")
                ),
                "row {index}: no dead marker"
            );
        }
    }
}

/// Proves a manifest absent from the first commit counts each of its names.
///
/// Covers: rust-run/new-manifest-counts-every-name
#[test]
fn new_manifest_counts_every_name() {
    let root = new_manifest_repo("deps-new-manifest");
    write_writes(
        &root,
        &[("src/Cargo.toml", "[dependencies]\nserde = \"1\"\n")],
    );
    let result = support::run(&root, &[FOLDER, TASK]);
    assert_eq!(
        result.expect("the task is done").text,
        format!("Task {TASK} of {FOLDER} done\n")
    );
    let events = events(&root);
    assert_eq!(
        added_pairs(&events),
        vec![("src/Cargo.toml".to_owned(), "serde".to_owned())]
    );
    assert_eq!(
        events
            .iter()
            .filter(|event| matches!(event, Event::DependenciesAdded(_)))
            .count(),
        1,
        "one dependencies_added line"
    );
}
