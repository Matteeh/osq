//! Proves the archived and worktree JSON against TypeScript's goldens.

use std::fs;
use std::path::Path;

use osq_core::{Feature, FeatureError, Invocation};
use osq_feature_show::ShowFeature;

mod git_repo;
use git_repo::{
    APPROVED, ARCHIVED, HOME_MARKER, Repo, Setup, append, base_text, replace_base, setup,
    spawn_home_child, write,
};

/// One golden row's setup, argument and `vcs.enabled`.
struct Row {
    /// The golden's file name.
    golden: &'static str,
    /// The change argument after `--json` is added.
    argument: &'static str,
    /// Whether the row writes `vcs.enabled` into `osq.toml`.
    vcs: bool,
    /// The git state the row builds.
    setup: Setup,
}

/// The seven rows of "Show JSON of an archived change".
fn archived_rows() -> [Row; 7] {
    [
        Row {
            golden: "archived-010.json",
            argument: "10",
            vcs: false,
            setup: Setup::None,
        },
        Row {
            golden: "archived-path-010.json",
            argument: ARCHIVED,
            vcs: false,
            setup: Setup::None,
        },
        Row {
            golden: "land-landed-010.json",
            argument: "10",
            vcs: false,
            setup: Setup::Landed,
        },
        Row {
            golden: "land-no-branch-vcs-010.json",
            argument: "10",
            vcs: true,
            setup: Setup::NoBranch,
        },
        Row {
            golden: "land-unmoved-010.json",
            argument: "10",
            vcs: true,
            setup: Setup::Worktree(ARCHIVED, 0),
        },
        Row {
            golden: "land-two-commits-010.json",
            argument: "10",
            vcs: true,
            setup: Setup::Worktree(ARCHIVED, 2),
        },
        Row {
            golden: "land-sync-stopped-010.json",
            argument: "10",
            vcs: false,
            setup: Setup::SyncStopped,
        },
    ]
}

/// Proves every archived setup prints TypeScript's full golden.
///
/// Covers: rust-show/show-json-of-an-archived-change
#[test]
fn show_json_of_an_archived_change() {
    if std::env::var_os(HOME_MARKER).is_none() {
        spawn_home_child("show_json_of_an_archived_change");
        return;
    }
    for row in archived_rows() {
        let name = row.golden.trim_end_matches(".json");
        let repo = Repo::new("show_json_of_an_archived_change", name, row.vcs);
        setup(&repo, row.setup);
        let output = run_text(&repo.root, &[row.argument, "--json"]).expect("the change is shown");
        assert_eq!(
            replace_base(&output, &repo.base),
            golden(row.golden),
            "{}",
            row.golden
        );
    }
}

/// Proves an osq worktree change prints TypeScript's full golden.
///
/// Covers: rust-show/show-json-of-a-worktree-change
#[test]
fn show_json_of_a_worktree_change() {
    if std::env::var_os(HOME_MARKER).is_none() {
        spawn_home_child("show_json_of_a_worktree_change");
        return;
    }
    let repo = Repo::new("show_json_of_a_worktree_change", "worktree-002", true);
    setup(&repo, Setup::Worktree(APPROVED, 1));
    let output = run_text(&repo.root, &["2", "--json"]).expect("the change is shown");
    let expected = replace_base(&golden("worktree-002.json"), &repo.base);
    assert_eq!(replace_base(&output, &repo.base), expected);
    assert!(
        output.contains(&base_text(&repo.base.join("worktree").join(APPROVED))),
        "{output}"
    );
}

/// Proves the land members the archived goldens leave empty.
///
/// Covers: rust-show/show-json-of-an-archived-change
#[test]
fn show_json_land_edges() {
    let repo = Repo::new("show_json_land_edges", "row", false);
    let folder = repo.root.join(ARCHIVED);
    write(
        &folder.join(".run/regressed/change.md"),
        "---\nreason: conflicting edits\n---\nStop here.\n",
    );
    append(
        &folder.join(".run/results/2.md"),
        "\n## Outside scope\n\n- A beta helper is unused.\n",
    );
    append(
        &folder.join("specs/beta/spec.md"),
        concat!(
            "\n## REMOVED Requirements\n\n- `### Requirement: Beta old`\n",
            "\n## RENAMED Requirements\n\n",
            "- FROM: `### Requirement: Beta before`\n",
            "- TO: `### Requirement: Beta after`\n",
        ),
    );
    let events = folder.join(".run/events/change.jsonl");
    let text = fs::read_to_string(&events)
        .expect("the events read")
        .replace(
            "\"findings\":[{\"kind\":\"scenario\"",
            "\"findings\":[{\"kind\":\"scenario\"},{\"kind\":\"scenario\"},{\"kind\":\"scenario\"",
        );
    fs::write(&events, text).expect("the events are written");
    let output = run_text(&repo.root, &["10", "--json"]).expect("the change is shown");
    for expected in [
        "\"reason\": \"conflicting edits\"",
        "\"message\": \"Stop here.\"",
        "\"outsideScope\": \"- A beta helper is unused.\"",
        "\"Beta old\"",
        "\"from\": \"Beta before\"",
        "\"to\": \"Beta after\"",
        "\"findings\": 3",
    ] {
        assert!(output.contains(expected), "missing {expected}: {output}");
    }
}

/// Runs show with arguments and returns its output text.
fn run_text(root: &Path, args: &[&str]) -> Result<String, FeatureError> {
    ShowFeature
        .run(&Invocation::new(
            root,
            "show",
            args.iter().map(|arg| (*arg).to_owned()).collect(),
        ))
        .map(|output| output.text)
}

/// The golden file's text.
fn golden(name: &str) -> String {
    fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/json-golden")
            .join(name),
    )
    .expect("the golden reads")
}
