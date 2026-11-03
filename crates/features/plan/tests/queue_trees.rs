//! Proves the queue reads changes in every tree when vcs is enabled, and
//! calls an archived change archived when its archive has not landed.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use osq_core::{Feature, FeatureError, Invocation, Output};
use osq_feature_plan::PlanFeature;

/// The four-item queue both commands use.
const QUEUE: &str = "## [a] A\n\nDepends on: nothing\n\nA.\n\n## [b] B\n\nDepends on: nothing\n\nB.\n\n## [c] C\n\nDepends on: nothing\n\nC.\n\n## [d] D\n\nDepends on: c\n\nD.\n";

/// The git identity the scratch repository itself carries.
const NAME: &str = "Osq Test";
/// The email of that identity.
const EMAIL: &str = "osq@example.com";

/// One scratch repository with a checkout, its worktrees and a queue.
#[derive(Debug)]
struct Repo {
    /// The folder holding the checkout and every worktree.
    scratch: PathBuf,
    /// The canonical checkout on `main`.
    checkout: PathBuf,
}

impl Repo {
    /// Creates the repository named after the row with `vcs.enabled` as given.
    fn new(name: &str, enabled: bool) -> Self {
        let base = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join("queue_trees")
            .join(name);
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).expect("the scratch folder is created");
        let scratch = fs::canonicalize(&base).expect("the scratch folder resolves");
        let checkout = scratch.join("checkout");
        fs::create_dir_all(&checkout).expect("the checkout folder is created");
        let repo = Self {
            checkout: fs::canonicalize(&checkout).expect("the checkout resolves"),
            scratch,
        };
        repo.git(&repo.checkout, &["init", "-q", "-b", "main"]);
        repo.git(&repo.checkout, &["config", "user.name", NAME]);
        repo.git(&repo.checkout, &["config", "user.email", EMAIL]);
        repo.git(&repo.checkout, &["config", "commit.gpgSign", "false"]);
        repo.write(&repo.checkout, "openspec/queue.md", QUEUE);
        repo.brief(&repo.checkout, "archive/001-a", "a");
        let worktrees = repo.scratch.join("worktrees");
        let config = format!(
            "[vcs]\nenabled = {enabled}\nauthor = \"{NAME} <{EMAIL}>\"\nworktreeRoot = \"{}\"\n",
            worktrees.display()
        );
        repo.write(&repo.checkout, "osq.toml", &config);
        repo.git(&repo.checkout, &["add", "-A"]);
        repo.git(&repo.checkout, &["commit", "-q", "-m", "initial"]);
        repo
    }

    /// Runs `git` in `dir` with only the scratch repository's own settings.
    fn git(&self, dir: &Path, args: &[&str]) -> String {
        let mut command = Command::new("git");
        command
            .args(args)
            .current_dir(dir)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CEILING_DIRECTORIES", &self.scratch)
            .env("GIT_CONFIG_COUNT", "1")
            .env("GIT_CONFIG_KEY_0", "maintenance.auto")
            .env("GIT_CONFIG_VALUE_0", "false");
        let output = command.output().expect("git starts");
        assert!(
            output.status.success(),
            "git {} failed in {}: {}",
            args.join(" "),
            dir.display(),
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8_lossy(&output.stdout).into_owned()
    }

    /// Writes one file under `dir`, creating its parent folders.
    fn write(&self, dir: &Path, relative: &str, text: &str) {
        assert!(
            dir.starts_with(&self.scratch),
            "the file sits in this repository"
        );
        let path = dir.join(relative);
        fs::create_dir_all(path.parent().expect("the file has a parent"))
            .expect("the file's folders are created");
        fs::write(path, text).expect("the file is written");
    }

    /// Writes a change folder's brief naming `item`, in any location.
    fn brief(&self, dir: &Path, folder: &str, item: &str) {
        self.write(
            dir,
            &format!("openspec/changes/{folder}/brief.md"),
            &format!("---\nqueue_item: {item}\n---\n\nA brief.\n"),
        );
    }

    /// Adds a branch `osq/<folder>` with a real worktree, giving its path.
    fn add_worktree(&self, folder: &str) -> PathBuf {
        let path = self.scratch.join("worktrees").join(folder);
        fs::create_dir_all(path.parent().expect("the worktree has a parent"))
            .expect("the worktree's folder is created");
        let branch = format!("osq/{folder}");
        self.git(&self.checkout, &["branch", &branch]);
        self.git(
            &self.checkout,
            &[
                "worktree",
                "add",
                "-q",
                path.to_str().expect("the worktree path is text"),
                &branch,
            ],
        );
        path
    }

    /// Adds an active change in a new worktree, approved with a proposal and task.
    fn add_active(&self, folder: &str, item: &str) -> PathBuf {
        let path = self.add_worktree(folder);
        self.brief(&path, folder, item);
        self.write(
            &path,
            &format!("openspec/changes/{folder}/.run/approved"),
            "",
        );
        self.write(
            &path,
            &format!("openspec/changes/{folder}/proposal.md"),
            "---\ntitle: P\n---\n",
        );
        self.write(
            &path,
            &format!("openspec/changes/{folder}/tasks/1.md"),
            "---\ntitle: T\n---\n",
        );
        path
    }

    /// Adds an archived change in a new worktree, written to no other tree.
    fn add_archived(&self, folder: &str, item: &str) {
        let path = self.add_worktree(folder);
        self.brief(&path, &format!("archive/{folder}"), item);
    }

    /// Adds the two worktrees the scenario names, neither written to `main`.
    fn add_changes(&self) {
        self.add_active("002-b", "b");
        self.add_archived("003-c", "c");
    }
}

/// Runs the feature's `queue` command in the repository's checkout.
fn run_queue(repo: &Repo) -> Result<Output, FeatureError> {
    PlanFeature::new().run(&Invocation::new(&repo.checkout, "queue", Vec::new()))
}

/// Runs `plan --next` in the repository's checkout.
fn run_plan(repo: &Repo) -> Result<Output, FeatureError> {
    PlanFeature::new().run(&Invocation::new(
        &repo.checkout,
        "plan",
        vec!["--next".to_owned()],
    ))
}

/// The exact result one row of the scenario gives.
enum Expected<'a> {
    /// The text of a successful command.
    Text(&'a str),
    /// The message of a failed `plan` command.
    Failed(&'a str),
    /// The new change folder a successful `plan` command writes.
    Folder(&'a str),
}

/// Proves every row of "Queue across worktrees".
///
/// Covers: rust-plan/queue-across-worktrees
#[test]
fn queue_across_worktrees() {
    let with_vcs = "  a: A [landed] change: 001 rejections: 0 changed since planned\n  b: B [approved] change: 002 rejections: 0 changed since planned\n  c: C [archived] change: 003 rejections: 0 changed since planned\n  d: D [unplanned] rejections: 0 unmet: c";
    let without_vcs = "  a: A [landed] change: 001 rejections: 0 changed since planned\n  b: B [unplanned] rejections: 0\n  c: C [unplanned] rejections: 0\n  d: D [unplanned] rejections: 0 unmet: c";
    let with_vcs_text = format!("Queue:\n{with_vcs}");
    let without_vcs_text = format!("Queue:\n{without_vcs}");
    let rows: [(&str, bool, bool, Expected<'_>); 4] = [
        (
            "with_vcs_queue",
            true,
            false,
            Expected::Text(&with_vcs_text),
        ),
        (
            "with_vcs_plan",
            true,
            true,
            Expected::Failed(
                "No queue item is eligible to plan.\n  - a: landed\n  - b: approved\n  - c: archived\n  - d: unplanned (waiting on c)",
            ),
        ),
        (
            "without_vcs_queue",
            false,
            false,
            Expected::Text(&without_vcs_text),
        ),
        ("without_vcs_plan", false, true, Expected::Folder("002-b")),
    ];
    for (name, enabled, plan, expected) in rows {
        let repo = Repo::new(name, enabled);
        repo.add_changes();
        let result = if plan {
            run_plan(&repo)
        } else {
            run_queue(&repo)
        };
        match (expected, result) {
            (Expected::Text(text), Ok(output)) => {
                assert_eq!(output.text.as_str(), text, "row {name}");
            }
            (
                Expected::Failed(message),
                Err(FeatureError::Failed {
                    command,
                    message: actual,
                    ..
                }),
            ) => assert_eq!(
                (command.as_str(), actual.as_str()),
                ("plan", message),
                "row {name}"
            ),
            (Expected::Folder(folder), Ok(_)) => {
                let path = repo.checkout.join("openspec").join("changes").join(folder);
                assert!(path.is_dir(), "row {name} creates {folder}");
                let brief = fs::read_to_string(path.join("brief.md")).expect("the brief reads");
                assert_eq!(
                    osq_kernel_storage::frontmatter_string(&brief, "queue_item").as_deref(),
                    Some("b"),
                    "row {name} queue_item"
                );
            }
            (expected, other) => {
                let message = format!(
                    "{}, got {other:?}",
                    match expected {
                        Expected::Text(_) => "the queue text",
                        Expected::Failed(_) => "a Failed plan error",
                        Expected::Folder(_) => "a new folder",
                    }
                );
                panic!("row {name} expects {message}")
            }
        }
    }
}

/// Proves `plan --next` reads a dead change that lives only in a worktree.
///
/// Covers: rust-plan/queue-across-worktrees
/// Covers: rust-plan/refused-next-items
#[test]
fn dead_change_in_a_worktree_blocks_planning() {
    let repo = Repo::new("with_vcs_dead_worktree", true);
    repo.add_active("002-b", "b");
    let dead = repo.add_active("003-c", "c");
    repo.write(
        &dead,
        "openspec/changes/003-c/.run/dead/1.md",
        "---\nreason: verify_red\n---\n",
    );
    let expected =
        "Queue planning is blocked by active failures:\n  - 003 1 (verify_red): osq retry 003 1";
    match run_plan(&repo) {
        Err(FeatureError::Failed {
            command, message, ..
        }) => assert_eq!((command.as_str(), message.as_str()), ("plan", expected)),
        other => panic!("the worktree's failure refuses, got {other:?}"),
    }
}
