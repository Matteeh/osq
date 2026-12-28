//! Proves a verify's dead marker holds its command so it reads back unchanged.

mod support;

use std::path::{Path, PathBuf};

use osq_kernel_specs::{Frontmatter, parse_frontmatter};

use support::{FOLDER, TASK};

/// One "Marker command reads back" row.
struct Row {
    /// The scratch folder's suffix and the assertion's label.
    name: &'static str,
    /// The task's `verify_starts`.
    start: &'static str,
    /// The task's verify command.
    task_verify: &'static str,
    /// The proposal's verify command.
    proposal_verify: &'static str,
    /// Extra `osq.toml` settings.
    settings: &'static str,
    /// The reason the task dies with.
    reason: &'static str,
    /// The command of the row's red verify.
    command: &'static str,
}

/// Every "Marker command reads back" row, in the table's order.
const ROWS: &[Row] = &[
    Row {
        name: "marker-command-task",
        start: "any",
        task_verify: r#"test "a\b" = "c""#,
        proposal_verify: "true",
        settings: "",
        reason: "verify_red",
        command: r#"test "a\b" = "c""#,
    },
    Row {
        name: "marker-command-timeout",
        start: "any",
        task_verify: r#"echo "a: b"; sleep 5"#,
        proposal_verify: "true",
        settings: "[timeouts]\ntaskTimeoutSeconds = 1\n",
        reason: "verify_red",
        command: r#"echo "a: b"; sleep 5"#,
    },
    Row {
        name: "marker-command-proposal",
        start: "any",
        task_verify: "true",
        proposal_verify: r#"node -e "process.exit(1)""#,
        settings: "",
        reason: "change_verify_red",
        command: r#"node -e "process.exit(1)""#,
    },
    Row {
        name: "marker-command-pre-spawn",
        start: "green",
        task_verify: r#"test "a" = "c""#,
        proposal_verify: "true",
        settings: "",
        reason: "verify_precondition",
        command: r#"test "a" = "c""#,
    },
];

/// The fake pi's executable path, made absolute for `pi.bin`.
fn fake_pi() -> String {
    support::fixture("fake-pi")
        .join("run.sh")
        .to_string_lossy()
        .into_owned()
}

/// A YAML double-quoted scalar holding `text` unchanged.
fn quote(text: &str) -> String {
    text.replace('\\', "\\\\").replace('"', "\\\"")
}

/// A task file whose verify runs `command` after starting `start`.
fn task_markdown(start: &str, command: &str) -> String {
    format!(
        "---\ntitle: When run, it works\nverify: \"{}\"\nverify_starts: {start}\nscope:\n  - src/**\nentry: []\n---\n## Acceptance\n\n- [ ] When run, it works\n",
        quote(command)
    )
}

/// Rewrites the fixture proposal's `verify:` line to run `command`.
fn rewrite_proposal_verify(root: &Path, command: &str) {
    let relative = format!("openspec/changes/{FOLDER}/proposal.md");
    let text = support::read_text(root, &relative);
    let updated: Vec<String> = text
        .lines()
        .map(|line| {
            if line.starts_with("verify:") {
                format!("verify: \"{}\"", quote(command))
            } else {
                line.to_owned()
            }
        })
        .collect();
    support::write(root, &relative, format!("{}\n", updated.join("\n")));
}

/// A committed fixture whose task and proposal verify with the row's commands.
fn repo(row: &Row) -> PathBuf {
    let root = support::repo(row.name);
    let config = format!(
        "[executor]\nharness = \"pi\"\n\n[pi]\nbin = \"{}\"\n\n{}",
        fake_pi(),
        row.settings
    );
    support::write(&root, "osq.toml", config);
    support::write(&root, "fake-pi-mode", "done");
    support::write(
        &root,
        &format!("openspec/changes/{FOLDER}/tasks/{TASK}.md"),
        task_markdown(row.start, row.task_verify),
    );
    rewrite_proposal_verify(&root, row.proposal_verify);
    support::write_seal(&root);
    root
}

/// One top-level frontmatter string field, or none when missing or not a string.
fn string_field(frontmatter: &Frontmatter, key: &str) -> Option<String> {
    frontmatter
        .data
        .iter()
        .find(|(name, _)| name.as_str() == Some(key))
        .and_then(|(_, value)| value.as_str())
        .map(ToOwned::to_owned)
}

/// Proves every row of the "Marker command reads back" table.
///
/// Covers: rust-run/marker-command-reads-back
#[test]
fn marker_command_reads_back() {
    for row in ROWS {
        let root = repo(row);
        let result = support::run(&root, &[FOLDER, TASK]);
        assert_eq!(
            result.expect_err("the row dies").to_string(),
            format!("run failed: task {TASK} of {FOLDER} died: {}", row.reason),
            "{}",
            row.name
        );
        let marker = support::read_text(
            &root,
            &format!("openspec/changes/{FOLDER}/.run/dead/{TASK}.md"),
        );
        let frontmatter = parse_frontmatter(&marker)
            .unwrap_or_else(|error| panic!("{}: marker frontmatter parses: {error:?}", row.name));
        assert_eq!(
            string_field(&frontmatter, "reason").as_deref(),
            Some(row.reason),
            "{}",
            row.name
        );
        assert_eq!(
            string_field(&frontmatter, "command").as_deref(),
            Some(row.command),
            "{}",
            row.name
        );
    }
}
