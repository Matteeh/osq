//! Proves that the planner is told what was said before, and that the
//! conversation can be read.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use osq_core::{Access, Call, Feature, FeatureError, Invocation, Operation, Reply};
use osq_feature_plan::PlanFeature;
use serde_json::{Value, json};

/// The fixed clock of the first run: `2026-10-21T12:00:00.000Z`.
const NOW: i64 = 1_792_584_000_000;

/// The line a prompt with notes ends with.
const CLOSING: &str = "When you are done, end with a short message to the person in plain words: what you changed, or the one question you need answered.";

/// Builds a committed repository with the unapproved change `001-a` and a fake
/// pi that keeps its prompt in `<scratch>/prompt.txt` and says `Answer <n>.`.
fn build(name: &str) -> (PathBuf, PathBuf) {
    let scratch = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("plan_talk")
        .join(name);
    let _ = fs::remove_dir_all(&scratch);
    let root = scratch.join("repo");
    let folder = root.join("openspec/changes/001-a");
    fs::create_dir_all(&folder).expect("the change folder is created");
    let prompt = scratch.join("prompt.txt");
    let said = r#"{"type":"message_end","message":{"role":"assistant","content":[{"type":"text","text":"TEXT"}]}}"#;
    let mode = format!(
        "printf x >> '{count}'\nprintf '%s' \"$last\" > '{prompt}'\nn=$(wc -c < '{count}' | tr -d ' ')\nprintf '%s\\n' '{thinking}'\nprintf '%s\\n' '{answer}'\"$n\"'{end}'\n",
        count = scratch.join("count").display(),
        prompt = prompt.display(),
        thinking = said.replace("TEXT", "Thinking."),
        answer = said.replace(r#"TEXT"}]}}"#, "Answer "),
        end = r#"."}]}}"#,
    );
    let pi = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/plan-run/fake-pi.sh");
    let config = format!(
        "[executor]\nharness = \"pi\"\n\n[planner]\nharness = \"pi\"\nmodel = \"m\"\n\n[vcs]\nenabled = true\nauthor = \"osq <osq@example.com>\"\nworktreeRoot = \"{}\"\n\n[pi]\nbin = \"{}\"\n",
        scratch.join("worktrees").display(),
        pi.display()
    );
    for (path, text) in [
        (
            folder.join("proposal.md"),
            "---\ntitle: A\nverify: \"true\"\n---\n",
        ),
        (folder.join("plan-prompt.md"), "# Prompt\n"),
        (root.join(".plan-run-mode"), mode.as_str()),
        (root.join("osq.toml"), config.as_str()),
    ] {
        fs::write(path, text).expect("a fixture file is written");
    }
    for args in [
        &["init", "-q", "-b", "main"][..],
        &["add", "-A"],
        &["commit", "-q", "-m", "fixture"],
    ] {
        git(&root, args);
    }
    (root, prompt)
}

/// Runs `git` with isolated settings and a test identity.
fn git(root: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args(["-c", "user.name=Osq Tester"])
        .args(["-c", "user.email=tester@example.com"])
        .args(["-c", "maintenance.auto=false"])
        .args(args)
        .current_dir(root)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .status()
        .expect("git starts");
    assert!(status.success(), "git {args:?}");
}

/// Runs the planner worker `minutes` after the first run, with `notes`.
fn plan(root: &Path, minutes: i64, notes: Option<&str>) {
    let mut arguments: Vec<String> = ["001", "--run", "--worker"].map(str::to_owned).to_vec();
    if let Some(notes) = notes {
        arguments.extend(["--notes".to_owned(), notes.to_owned()]);
    }
    PlanFeature::at(NOW + minutes * 60_000)
        .run(&Invocation::new(root, "plan", arguments))
        .expect("the worker runs");
}

/// Asks the `talk` operation about `change`.
fn talk(root: &Path, change: &str) -> Result<Reply, FeatureError> {
    PlanFeature::new().call(&Call::new(root, "talk", json!({ "change": change })))
}

/// The messages `talk` answers, as speaker and text.
fn messages(root: &Path) -> Vec<(String, String)> {
    let reply = talk(root, "001").expect("the conversation reads");
    let Value::Array(messages) = reply.document["messages"].clone() else {
        panic!("messages is a list");
    };
    messages
        .iter()
        .map(|message| {
            let field = |name: &str| message[name].as_str().expect("a text").to_owned();
            (field("from"), field("text"))
        })
        .collect()
}

/// Proves the second and third run are told what was said before them.
///
/// Covers: rust-plan/a-planner-that-remembers
#[test]
fn a_planner_that_remembers() {
    let (root, prompt) = build("remembers");
    let told = || fs::read_to_string(&prompt).expect("the prompt is kept");

    plan(&root, 0, Some("Make it small"));
    assert_eq!(
        told(),
        format!("# Prompt\n\n\n## Notes from the human\n\nMake it small\n\n{CLOSING}")
    );
    plan(&root, 1, Some("Smaller"));
    assert_eq!(
        told(),
        format!(
            "# Prompt\n\n\n## The conversation so far\n\nThe person:\n\nMake it small\n\nYou:\n\nAnswer 1.\n\n## Notes from the human\n\nSmaller\n\n{CLOSING}"
        )
    );
    plan(&root, 2, None);
    assert_eq!(told(), "# Prompt\n", "a run without notes is told nothing");
}

/// Proves the operation answers the conversation, oldest message first.
///
/// Covers: rust-plan/reading-the-conversation
#[test]
fn reading_the_conversation() {
    let (root, _) = build("reading");
    assert_eq!(messages(&root), []);

    plan(&root, 0, Some("Make it small"));
    plan(&root, 1, None);
    let pair = |from: &str, text: &str| (from.to_owned(), text.to_owned());
    assert_eq!(
        messages(&root),
        [
            pair("person", "Make it small"),
            pair("planner", "Answer 1."),
            pair("planner", "Answer 2."),
        ]
    );
    let reply = talk(&root, "001").expect("the conversation reads");
    assert_eq!(
        reply.document["messages"][0]["at"],
        "2026-10-21T12:00:00.000Z"
    );

    let missing = talk(&root, "9").expect_err("no such change");
    assert_eq!(
        missing,
        PlanFeature::new()
            .call(&Call::new(&root, "list_files", json!({"change": "9"})))
            .expect_err("no such change")
    );
}

/// Proves the operation's name, access, path and input.
///
/// Covers: rust-plan/reading-the-conversation
#[test]
fn talk_operation() {
    let operations = PlanFeature::new().operations();
    assert_eq!(
        operations.last(),
        Some(
            &Operation::new(
                "talk",
                "Read what a person and the planner said about a plan"
            )
            .with_access(Access::Read)
            .at_path("changes/{change}/talk")
            .with_input("change", "the change's id or full folder name")
        )
    );
}
