//! Proves the graph operation and its document against TypeScript's goldens.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use osq_core::{Access, Call, Feature, FeatureError};
use osq_feature_show::ShowFeature;
use serde_json::{Value, json};

mod git_repo;
use git_repo::{
    APPROVED, ARCHIVED, HOME_MARKER, Repo, Setup, copy_dir, replace_base, scratch, setup,
    spawn_home_child, write,
};

/// The marker that says the git-command test runs with a traced git.
const TRACE_MARKER: &str = "OSQ_SHOW_GRAPH_GIT_TRACE";

/// Calls the graph operation.
fn call_graph(root: &Path) -> Value {
    ShowFeature
        .call(&Call::new(root, "graph", json!({})))
        .map(|reply| reply.document)
        .expect("the graph operation answers")
}

/// Calls the change operation.
fn call_change(root: &Path, folder: &str) -> Value {
    ShowFeature
        .call(&Call::new(root, "change", json!({ "change": folder })))
        .map(|reply| reply.document)
        .expect("the change operation answers")
}

/// Reads one graph golden, parsed as JSON.
fn golden(name: &str, base: &Path) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/graph-golden")
        .join(name);
    let text = fs::read_to_string(path).expect("the golden reads");
    let text = replace_base(&text, base);
    serde_json::from_str(&text).expect("the golden parses")
}

/// The path of the `graph-project` fixture.
fn graph_fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/graph-project")
}

/// Sorts a document's edges by key, leaving other members alone.
fn edges_ordered(mut document: Value) -> Value {
    let Some(edges) = document["edges"].as_array_mut() else {
        return document;
    };
    edges.sort_by(|left, right| {
        left["key"]
            .as_str()
            .unwrap_or_default()
            .cmp(right["key"].as_str().unwrap_or_default())
    });
    document
}

/// Finds a change node by its folder key.
fn node<'a>(document: &'a Value, folder: &str) -> &'a Value {
    document["changes"]
        .as_array()
        .expect("changes is an array")
        .iter()
        .find(|node| node["folderKey"] == json!(folder))
        .unwrap_or_else(|| panic!("the graph holds {folder}"))
}

/// Proves the feature offers `graph` after `change` and fails naming graph.
///
/// Covers: rust-show/graph-operation-offered
#[test]
fn graph_operation_offered() {
    let operations = ShowFeature.operations();
    assert_eq!(operations.len(), 3, "three operations are offered");
    assert_eq!(operations[0].name, "change");
    let graph = &operations[1];
    assert_eq!(graph.name, "graph");
    assert_eq!(
        graph.summary,
        "Every change and capability, and which change needs, reads or writes which"
    );
    assert_eq!(graph.access, Access::Read);
    assert_eq!(graph.path.as_deref(), Some("graph"));
    assert!(graph.inputs.is_empty(), "no input is declared");
    assert_eq!(operations[2].name, "actions");

    let root = scratch("graph_document", "graph-operation-offered");
    write(&root.join("osq.toml"), "[vcs]\nenabled = \"yes\"\n");
    let error = ShowFeature
        .call(&Call::new(&root, "graph", json!({})))
        .expect_err("a bad config fails");
    assert!(
        matches!(&error, FeatureError::Failed { .. }),
        "expected Failed: {error}"
    );
    assert!(error.to_string().starts_with("graph failed: "), "{error}");
}

/// Proves every fixture graph equals its TypeScript golden.
///
/// Covers: rust-show/fixture-graphs
#[test]
fn fixture_graphs() {
    if std::env::var_os(HOME_MARKER).is_none() {
        spawn_home_child("fixture_graphs");
        return;
    }
    let base = scratch("fixture_graphs", "graph-project");
    let root = base.join("checkout");
    copy_dir(&graph_fixture(), &root);
    let actual = edges_ordered(call_graph(&root));
    let expected = edges_ordered(golden("graph-project.json", &base));
    assert_eq!(actual, expected, "graph-project.json");

    let repo = Repo::new("fixture_graphs", "show-project", false);
    setup(&repo, Setup::None);
    let actual = edges_ordered(call_graph(&repo.root));
    let expected = edges_ordered(golden("show-project.json", &repo.base));
    assert_eq!(actual, expected, "show-project.json");

    let repo = Repo::new("fixture_graphs", "worktree", true);
    setup(&repo, Setup::Worktree(ARCHIVED, 1));
    let actual = edges_ordered(call_graph(&repo.root));
    let expected = edges_ordered(golden("worktree.json", &repo.base));
    assert_eq!(actual, expected, "worktree.json");
}

/// Proves one unreadable proposal keeps its node without hiding others.
///
/// Covers: rust-show/an-odd-change-hides-nothing
#[test]
fn an_odd_change_hides_nothing() {
    let base = scratch("graph_document", "odd-change");
    let root = base.join("checkout");
    copy_dir(&graph_fixture(), &root);
    write(
        &root.join("openspec/changes/004-active/proposal.md"),
        "---\ntitle: [\nverify: node -e \"\"\n---\n## Goal\n\nGoal.\n",
    );
    let document = call_graph(&root);
    let odd = node(&document, "004-active");
    assert_eq!(odd["title"], json!("004-active"));
    assert_eq!(odd["nextStep"], Value::Null);
    assert_eq!(odd["doneCount"], json!(2));
    let first = node(&document, "001-first");
    assert_eq!(first["title"], json!("The first"));
}

/// Proves each graph next step matches the change document's or is null.
///
/// Covers: rust-show/the-next-step-in-both-documents
#[test]
fn next_step_in_both_documents() {
    if std::env::var_os(HOME_MARKER).is_none() {
        spawn_home_child("next_step_in_both_documents");
        return;
    }
    let rows = [
        ("none", false, Setup::None),
        ("landed", false, Setup::Landed),
        ("no-branch", true, Setup::NoBranch),
        ("worktree-archived", true, Setup::Worktree(ARCHIVED, 1)),
        ("worktree-approved", true, Setup::Worktree(APPROVED, 1)),
        ("sync-stopped", false, Setup::SyncStopped),
    ];
    for (name, vcs, setup_kind) in rows {
        let repo = Repo::new("next_step_in_both_documents", name, vcs);
        setup(&repo, setup_kind);
        let document = call_graph(&repo.root);
        let nodes = document["changes"].as_array().expect("changes is an array");
        assert!(!nodes.is_empty(), "{name}: the graph lists changes");
        for node in nodes {
            let folder = node["folderKey"].as_str().expect("folderKey is text");
            let change = call_change(&repo.root, folder);
            let expected = expected_next(&change);
            assert_eq!(node["nextStep"], expected, "{name}: {folder}");
        }
    }
}

/// The graph next step a change document predicts.
fn expected_next(change: &Value) -> Value {
    let landed = change["nextStep"]["state"] == json!("landed");
    if landed || change["state"] == json!("rejected") {
        Value::Null
    } else {
        change["nextStep"].clone()
    }
}

/// Proves one harness and model sums its input over several task streams.
///
/// Covers: rust-show/tokens-of-several-tasks
#[test]
fn tokens_of_several_tasks() {
    let root = scratch("graph_document", "tokens");
    let change = root.join("openspec/changes/001-a");
    write(
        &change.join("proposal.md"),
        "---\ntitle: Tokens\nverify: node -e \"\"\n---\n## Goal\n\nGoal.\n",
    );
    for (task, model) in [("1", "b"), ("2", "a"), ("3", "b")] {
        write(
            &change.join(format!(".run/events/{task}.jsonl")),
            &format!(
                "{{\"type\":\"tokens\",\"timestamp\":\"2026-10-01T00:00:00.000Z\",\"data\":{{\"harness\":\"pi\",\"model\":\"{model}\",\"input\":5}}}}\n"
            ),
        );
    }
    let document = call_graph(&root);
    let tokens = node(&document, "001-a")["execution"]["tokens"]
        .as_array()
        .expect("tokens is an array");
    assert_eq!(tokens.len(), 2);
    assert_eq!(tokens[0]["harness"], json!("pi"));
    assert_eq!(tokens[0]["model"], json!("a"));
    assert_eq!(tokens[0]["input"], json!(5));
    assert_eq!(tokens[1]["harness"], json!("pi"));
    assert_eq!(tokens[1]["model"], json!("b"));
    assert_eq!(tokens[1]["input"], json!(10));
}

/// Runs this test in a child whose git writes a trace file.
fn spawn_trace_child(name: &str) {
    let base = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("graph_document_trace")
        .join(name);
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).expect("the trace folder is created");
    let home = base.join("home");
    fs::create_dir_all(&home).expect("the home is created");
    let trace = base.join("git-trace.jsonl");
    let status = Command::new(std::env::current_exe().expect("the test binary is known"))
        .args(["--exact", name, "--nocapture"])
        .env(TRACE_MARKER, &trace)
        .env("GIT_TRACE2_EVENT", &trace)
        .env("HOME", &home)
        .status()
        .expect("the child starts");
    assert!(status.success(), "the traced-git child fails");
}

/// Calls the graph with a fresh trace file and counts the git commands it starts.
fn traced_call(root: &Path, trace: &Path) -> (Value, usize) {
    let _ = fs::remove_file(trace);
    let document = call_graph(root);
    let count = fs::read_to_string(trace)
        .expect("the traced git writes a trace file")
        .lines()
        .filter(|line| line.contains("\"event\":\"start\""))
        .count();
    (document, count)
}

/// Counts the change nodes of a graph document.
fn change_count(document: &Value) -> usize {
    document["changes"]
        .as_array()
        .expect("changes is an array")
        .len()
}

/// Copies the archived change to a new folder with a dead marker.
fn add_dead_archived(repo: &Repo, folder: &str) {
    let target = repo.root.join("openspec/changes/archive").join(folder);
    copy_dir(&repo.root.join(ARCHIVED), &target);
    write(
        &target.join(".run/dead/1.md"),
        "---\nreason: verify_red\n---\nTask verification failed.\n",
    );
}

/// Proves the graph starts no more git commands as the archive grows.
///
/// Covers: rust-show/git-commands-of-a-long-archive
#[test]
fn git_commands_of_a_long_archive() {
    if std::env::var_os(TRACE_MARKER).is_none() {
        spawn_trace_child("git_commands_of_a_long_archive");
        return;
    }
    let trace = PathBuf::from(
        std::env::var_os("GIT_TRACE2_EVENT").expect("the child names its trace file"),
    );
    let repo = Repo::new("git_commands_of_a_long_archive", "show-project", true);
    setup(&repo, Setup::Landed);
    let (first, first_count) = traced_call(&repo.root, &trace);
    let first_changes = change_count(&first);
    for folder in ["011-first", "012-second", "013-third"] {
        add_dead_archived(&repo, folder);
    }
    repo.commit_all(&repo.root, "three more archived");
    let (second, second_count) = traced_call(&repo.root, &trace);
    assert_eq!(change_count(&second), first_changes + 3);
    assert_eq!(
        second_count, first_count,
        "the git command count does not grow with the archive"
    );
}
