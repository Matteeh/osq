//! Proves the archived changes the loop lists as land candidates.

mod pass_support;

use std::fs;
use std::path::{Path, PathBuf};

use osq_core::{LandCandidate, LandMode};
use osq_kernel_config::{Config, load_config};
use osq_kernel_loop::{ArchivedChange, land_candidates};
use pass_support::{git, osq_worktree, repository, scratch, write_file};

/// The `osq.toml` that turns git on.
const GIT_ON: &str = "[vcs]\nenabled = true\nauthor = \"Test <test@example.com>\"\n";

/// The `osq.toml` that turns git off.
const GIT_OFF: &str = "[vcs]\nenabled = false\n";

/// The `osq.toml` that lands changes by hand unless a proposal says otherwise.
const LAND_MANUAL: &str =
    "[vcs]\nenabled = true\nauthor = \"Test <test@example.com>\"\n[land]\ndefault = \"manual\"\n";

/// The proposal of the change `main` holds as landed.
const LANDED: &str = "---\ntitle: \"Landed\"\n---\n";

/// Every worktree change row of "Candidates by worktree".
const ROWS: &[&str] = &[
    "002-auto",
    "003-manual",
    "004-plain",
    "005-stopped",
    "006-waits",
    "007-stacked",
    "008-active",
    "010-merged",
];

/// One built test repository with its commits.
struct Case {
    /// The project root.
    root: PathBuf,
    /// The default branch's commit.
    default_tip: String,
    /// Each row folder with its branch commit.
    tips: Vec<(String, String)>,
}

impl Case {
    /// The branch commit of one row folder.
    fn tip(&self, folder: &str) -> String {
        self.tips
            .iter()
            .find(|(name, _)| name == folder)
            .map(|(_, tip)| tip.clone())
            .expect("the row has a branch commit")
    }
}

/// The proposal of one row folder.
fn proposal_for(folder: &str) -> &'static str {
    match folder {
        "002-auto" => "---\ntitle: \"002\"\nland: auto\n---\n",
        "003-manual" => "---\ntitle: \"003\"\nland: manual\n---\n",
        "006-waits" => "---\ntitle: \"006\"\ndepends_on: [\"001\", \"002\", \"009\"]\n---\n",
        _ => "---\ntitle: \"A change\"\n---\n",
    }
}

/// Commits every change in one tree.
fn commit(tree: &Path, message: &str) {
    git(tree, &["add", "-A"]);
    git(tree, &["commit", "-m", message]);
}

/// One branch's commit in a tree.
fn branch_tip(tree: &Path, branch: &str) -> String {
    git(tree, &["rev-parse", branch]).trim().to_owned()
}

/// Writes one row's change folder and commits it on its worktree branch.
fn add_row(root: &Path, folder: &str) -> (PathBuf, String) {
    let tree = osq_worktree(root, folder);
    let relative = if folder == "008-active" {
        format!("openspec/changes/{folder}")
    } else {
        format!("openspec/changes/archive/{folder}")
    };
    write_file(
        &tree,
        &format!("{relative}/proposal.md"),
        proposal_for(folder),
    );
    match folder {
        "005-stopped" => write_file(
            &tree,
            &format!("{relative}/.run/regressed/change.md"),
            "---\nreason: sync_failed\n---\n",
        ),
        "007-stacked" => write_file(
            &tree,
            &format!("{relative}/.run/stacked-on"),
            "001-landed sha256:0\n002-auto sha256:0\n",
        ),
        _ => {}
    }
    commit(&tree, folder);
    if folder == "010-merged" {
        write_file(
            root,
            &format!("{relative}/proposal.md"),
            proposal_for(folder),
        );
        commit(root, "main holds the change");
    }
    let tip = branch_tip(&tree, "HEAD");
    (tree, tip)
}

/// Builds the repository of "Candidates by worktree" for one test row.
fn build_case(row: &str) -> Case {
    let root = scratch("land_candidates", row);
    repository(
        &root,
        &[
            ("osq.toml", GIT_ON),
            ("openspec/changes/archive/001-landed/proposal.md", LANDED),
        ],
    );
    let tips = ROWS
        .iter()
        .map(|folder| {
            let (_, tip) = add_row(&root, folder);
            ((*folder).to_owned(), tip)
        })
        .collect();
    Case {
        default_tip: branch_tip(&root, "main"),
        root,
        tips,
    }
}

/// Builds one expected archived change.
fn change(
    case: &Case,
    folder: &str,
    id: &str,
    mode: LandMode,
    stopped: bool,
    waiting_on: &[&str],
) -> ArchivedChange {
    ArchivedChange {
        folder: folder.to_owned(),
        candidate: LandCandidate {
            id: id.to_owned(),
            mode,
            stopped,
            waiting_on: waiting_on.iter().map(|id| (*id).to_owned()).collect(),
            tried: false,
        },
        default_tip: Some(case.default_tip.clone()),
        branch_tip: Some(case.tip(folder)),
    }
}

/// Proves every row of "Candidates by worktree".
///
/// Covers: rust-loop/candidates-by-worktree
#[test]
fn candidates_by_worktree() {
    let case = build_case("worktree");
    let config = load_config(&case.root).expect("the repository's osq.toml reads");
    let found = land_candidates(&case.root, &config).expect("the candidates read");

    assert_eq!(
        found,
        vec![
            change(&case, "002-auto", "002", LandMode::Auto, false, &[]),
            change(&case, "003-manual", "003", LandMode::Manual, false, &[]),
            change(&case, "004-plain", "004", LandMode::Auto, false, &[]),
            change(&case, "005-stopped", "005", LandMode::Auto, true, &[]),
            change(
                &case,
                "006-waits",
                "006",
                LandMode::Auto,
                false,
                &["002", "009"]
            ),
            change(
                &case,
                "007-stacked",
                "007",
                LandMode::Auto,
                false,
                &["002-auto"]
            ),
        ]
    );
}

/// Proves every row of "Candidates by config".
///
/// Covers: rust-loop/candidates-by-config
#[test]
fn candidates_by_config() {
    let case = build_case("config");
    write_file(&case.root, "osq.toml", LAND_MANUAL);
    let config = load_config(&case.root).expect("the manual osq.toml reads");
    let found = land_candidates(&case.root, &config).expect("the manual candidates read");
    let modes: Vec<(&str, LandMode)> = found
        .iter()
        .map(|change| (change.folder.as_str(), change.candidate.mode))
        .collect();
    assert_eq!(
        modes,
        vec![
            ("002-auto", LandMode::Auto),
            ("003-manual", LandMode::Manual),
            ("004-plain", LandMode::Manual),
            ("005-stopped", LandMode::Manual),
            ("006-waits", LandMode::Manual),
            ("007-stacked", LandMode::Manual),
        ]
    );

    write_file(&case.root, "osq.toml", GIT_OFF);
    let off = load_config(&case.root).expect("the git-off osq.toml reads");
    assert_eq!(
        land_candidates(&case.root, &off).expect("git off lists no candidate"),
        Vec::<ArchivedChange>::new()
    );
}

/// The mode `003-changes` gets with the given patterns, when its proposal
/// says `auto`.
fn mode_with(root: &Path, patterns: &str) -> LandMode {
    write_file(
        root,
        "osq.toml",
        &format!("{GIT_ON}[land]\nmanualFor = {patterns}\n"),
    );
    let config = load_config(root).expect("the osq.toml reads");
    let found = land_candidates(root, &config).expect("the candidates read");
    assert_eq!(found.len(), 1);
    found[0].candidate.mode
}

/// Proves every row of "Changes a person lands".
///
/// Covers: rust-loop/changes-a-person-lands
#[test]
fn changes_a_person_lands() {
    let root = scratch("land_candidates", "manual-for");
    repository(&root, &[("osq.toml", GIT_ON), ("old.txt", "moved\n")]);
    let (tree, _) = add_row(&root, "002-auto");
    write_file(&tree, "packages/ui/src/app.tsx", "a screen\n");
    git(&tree, &["mv", "old.txt", "new.txt"]);
    commit(&tree, "the work");
    write_file(&root, "docs/index.html", "only main changed this\n");
    commit(&root, "main moves on");

    let rows = [
        ("[]", LandMode::Auto),
        ("[\"packages/**\"]", LandMode::Manual),
        ("[\"docs/**\"]", LandMode::Auto),
        ("[\"docs/**\", \"packages/ui/\"]", LandMode::Manual),
        ("[\"packages/*\"]", LandMode::Auto),
        ("[\"old.txt\"]", LandMode::Manual),
    ];
    for (patterns, mode) in rows {
        assert_eq!(mode_with(&root, patterns), mode, "{patterns}");
    }

    git(&root, &["checkout", "-q", "--orphan", "lone"]);
    git(&root, &["commit", "-q", "-m", "a history of its own"]);
    git(&root, &["branch", "-q", "-M", "lone", "main"]);
    assert_eq!(mode_with(&root, "[\"docs/**\"]"), LandMode::Manual);
}

/// Proves a root outside a repository with git on lists no candidate.
///
/// Covers: rust-loop/candidates-by-config
#[test]
fn candidates_without_repository() {
    let root = scratch("land_candidates", "without-repository");
    write_file(&root, "osq.toml", GIT_ON);
    let config = load_config(&root).expect("the osq.toml reads");
    assert_eq!(
        land_candidates(&root, &config).expect("a plain folder lists no candidate"),
        Vec::<ArchivedChange>::new()
    );
}

/// Proves a worktree on a branch that is not `osq/<folder>`, and the root
/// worktree itself, hold no candidate.
///
/// Covers: rust-loop/candidates-by-worktree
#[test]
fn candidates_skip_other_branches_and_the_root() {
    let root = scratch("land_candidates", "other-branches");
    repository(&root, &[("osq.toml", GIT_ON), ("README.md", "root\n")]);
    let parent = root.parent().expect("the scratch root has a parent");
    let name = root
        .file_name()
        .expect("the scratch root has a name")
        .to_string_lossy();
    for (branch, folder) in [
        ("001-a", "001-a"),
        ("xyzzy/002-b", "002-b"),
        ("001-c", "001-c"),
    ] {
        let safe = branch.replace('/', "-");
        let path = parent.join(format!("{name}-{safe}-worktree"));
        let _ = fs::remove_dir_all(&path);
        let path_text = path.to_str().expect("the worktree path is UTF-8");
        git(&root, &["worktree", "add", path_text, "-b", branch]);
        write_file(
            &path,
            &format!("openspec/changes/archive/{folder}/proposal.md"),
            LANDED,
        );
        commit(&path, branch);
    }
    let tree = osq_worktree(&root, "004-d");
    write_file(&tree, "openspec/changes/archive/004-d/proposal.md", LANDED);
    commit(&tree, "004-d");
    git(&root, &["checkout", "-b", "osq/003-root"]);
    write_file(
        &root,
        "openspec/changes/archive/003-root/proposal.md",
        LANDED,
    );
    commit(&root, "root change");

    let config = load_config(&root).expect("the osq.toml reads");
    let found = land_candidates(&root, &config).expect("the candidates read");
    let folders: Vec<&str> = found.iter().map(|change| change.folder.as_str()).collect();
    assert_eq!(folders, vec!["004-d"]);
}

/// Proves a folder without leading digits takes its name as its id, an
/// unreadable proposal takes the config's mode and waits on nothing, and ties
/// sort by folder name.
///
/// Covers: rust-loop/candidates-by-worktree
#[test]
fn candidates_read_folder_edges() {
    let root = scratch("land_candidates", "folder-edges");
    repository(&root, &[("osq.toml", GIT_ON)]);
    active_proposal(&root, "012-active");
    let tree = osq_worktree(&root, "013-waits");
    write_file(
        &tree,
        "openspec/changes/archive/013-waits/proposal.md",
        "---\ntitle: \"013\"\ndepends_on: [\"012\"]\n---\n",
    );
    commit(&tree, "013-waits");
    for folder in ["alpha", "beta", "007-b", "007-a", "9-nine", "10-ten"] {
        let path = osq_worktree(&root, folder);
        let proposal = if folder == "alpha" {
            "---\ntitle: \"alpha\"\nland: sometimes\n---\n"
        } else {
            LANDED
        };
        write_file(
            &path,
            &format!("openspec/changes/archive/{folder}/proposal.md"),
            proposal,
        );
        commit(&path, folder);
    }
    let broken = osq_worktree(&root, "008-broken");
    write_file(
        &broken,
        "openspec/changes/archive/008-broken/proposal.md",
        LANDED,
    );
    fs::write(
        broken.join("openspec/changes/archive/008-broken/proposal.md"),
        [0xff],
    )
    .expect("the unreadable proposal is written");
    commit(&broken, "008-broken");

    let config = load_config(&root).expect("the osq.toml reads");
    let found = land_candidates(&root, &config).expect("the candidates read");
    let rows: Vec<(&str, &str, LandMode, Vec<&str>)> = found
        .iter()
        .map(|change| {
            (
                change.folder.as_str(),
                change.candidate.id.as_str(),
                change.candidate.mode,
                change
                    .candidate
                    .waiting_on
                    .iter()
                    .map(String::as_str)
                    .collect(),
            )
        })
        .collect();
    assert_eq!(
        rows,
        vec![
            ("007-a", "007", LandMode::Auto, vec![]),
            ("007-b", "007", LandMode::Auto, vec![]),
            ("008-broken", "008", LandMode::Auto, vec![]),
            ("9-nine", "9", LandMode::Auto, vec![]),
            ("10-ten", "10", LandMode::Auto, vec![]),
            ("013-waits", "013", LandMode::Auto, vec!["012"]),
            ("alpha", "alpha", LandMode::Auto, vec![]),
            ("beta", "beta", LandMode::Auto, vec![]),
        ]
    );
}

/// Writes one active change's proposal under the root.
fn active_proposal(root: &Path, folder: &str) {
    write_file(
        root,
        &format!("openspec/changes/{folder}/proposal.md"),
        LANDED,
    );
}

/// Proves the config's default branch decides which archived change landed.
///
/// Covers: rust-loop/candidates-by-worktree
#[test]
fn candidates_read_the_config_default_branch() {
    let root = scratch("land_candidates", "default-branch");
    repository(&root, &[("osq.toml", GIT_ON), ("README.md", "root\n")]);
    git(&root, &["branch", "trunk"]);
    let tree = osq_worktree(&root, "001-a");
    write_file(&tree, "openspec/changes/archive/001-a/proposal.md", LANDED);
    commit(&tree, "001-a");
    write_file(&root, "openspec/changes/archive/001-a/proposal.md", LANDED);
    commit(&root, "main holds the change");
    let trunk = branch_tip(&root, "trunk");

    let mut config = Config::default();
    config.vcs.enabled = true;
    config.vcs.default_branch = Some("trunk".to_owned());
    let found = land_candidates(&root, &config).expect("the candidates read");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].folder, "001-a");
    assert_eq!(found[0].default_tip.as_deref(), Some(trunk.as_str()));
}
