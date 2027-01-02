//! Proves the export feature's commands, refusals and exported folders.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command as ProcessCommand;

use osq_core::{Command, CommandGroup, Feature, FeatureError, Invocation, Output};
use osq_feature_export::ExportFeature;

/// The author every scratch repository's commits carry.
const AUTHOR: &str = "t <t@t>";

/// A fresh empty scratch folder under `CARGO_TARGET_TMPDIR`.
fn scratch(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("export_feature")
        .join(name);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("create the scratch folder");
    root
}

/// Writes one file under `root`, creating its parent folders.
fn write(root: &Path, relative: &str, bytes: impl AsRef<[u8]>) {
    let path = root.join(relative);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create the file's folders");
    }
    fs::write(path, bytes).expect("write the file");
}

/// Every file under `root`, as relative path and bytes.
fn tree(root: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut files = BTreeMap::new();
    collect(root, root, &mut files);
    files
}

/// Adds one folder's files to `files`, descending into its folders.
fn collect(base: &Path, folder: &Path, files: &mut BTreeMap<String, Vec<u8>>) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect(base, &path, files);
        } else {
            let relative = path
                .strip_prefix(base)
                .expect("the file sits under the base folder")
                .to_string_lossy()
                .replace('\\', "/");
            files.insert(relative, fs::read(&path).expect("read the file"));
        }
    }
}

/// A tree holding one file at `path` with `bytes`.
fn one(path: &str, bytes: &[u8]) -> BTreeMap<String, Vec<u8>> {
    BTreeMap::from([(path.to_owned(), bytes.to_vec())])
}

/// Runs the export feature's `export` with `args` at `root`.
fn run(root: &Path, args: &[&str]) -> Result<Output, FeatureError> {
    let args = args.iter().map(|arg| (*arg).to_owned()).collect();
    ExportFeature.run(&Invocation::new(root, "export", args))
}

/// The `Failed` message of an export error.
fn failed_message(error: FeatureError) -> String {
    match error {
        FeatureError::Failed {
            command, message, ..
        } => {
            assert_eq!(command, "export", "the failed command");
            message
        }
        other => panic!("expected a Failed export error, got {other:?}"),
    }
}

/// The project of "A project exported".
fn project(name: &str) -> PathBuf {
    let root = scratch(name);
    write(&root, "openspec/changes/002-b/proposal.md", "# 002\n");
    write(&root, "openspec/changes/002-b/.run/running/1.pid", "1\n");
    write(
        &root,
        "openspec/changes/archive/001-a/proposal.md",
        "# 001\n",
    );
    write(
        &root,
        "openspec/changes/archive/001-a/.run/events/change.jsonl",
        "{\"type\":\"archived\"}\n",
    );
    write(
        &root,
        "openspec/changes/rejected/003-c/.run/rejected.md",
        "---\nreason: \"no\"\n---\n",
    );
    write(&root, "openspec/queue.md", "- 001-a\n");
    write(&root, "openspec/.run/queue-approval.md", "approved\n");
    write(&root, "openspec/specs/alpha/spec.md", "# Alpha\n");
    write(&root, "src/main.rs", "fn main() {}\n");
    root
}

/// The files "A project exported" writes.
fn expected_project_export() -> BTreeMap<String, Vec<u8>> {
    let entries: [(&str, &[u8]); 6] = [
        ("openspec/.run/queue-approval.md", b"approved\n"),
        ("openspec/changes/002-b/proposal.md", b"# 002\n"),
        (
            "openspec/changes/archive/001-a/.run/events/change.jsonl",
            b"{\"type\":\"archived\"}\n",
        ),
        ("openspec/changes/archive/001-a/proposal.md", b"# 001\n"),
        (
            "openspec/changes/rejected/003-c/.run/rejected.md",
            b"---\nreason: \"no\"\n---\n",
        ),
        ("openspec/queue.md", b"- 001-a\n"),
    ];
    entries
        .into_iter()
        .map(|(path, bytes)| (path.to_owned(), bytes.to_vec()))
        .collect()
}

/// Runs git in `repo` with the fixed test identity.
fn git(repo: &Path, args: &[&str]) {
    let output = ProcessCommand::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(args)
        .current_dir(repo)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .expect("git starts");
    assert!(
        output.status.success(),
        "git {args:?}: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

/// Builds a repository with a draft, a worktree approval and a stacked approval.
fn tree_repository(name: &str) -> (PathBuf, PathBuf) {
    let base = scratch(name);
    let repo = base.join("repo");
    let worktrees = base.join("worktrees");
    fs::create_dir_all(repo.join("openspec/changes/001-a")).expect("create the repository folder");
    write(
        &repo,
        "osq.toml",
        format!(
            "[vcs]\nenabled = true\nauthor = \"{AUTHOR}\"\nworktreeRoot = \"{}\"\n",
            worktrees.display()
        ),
    );
    write(&repo, "openspec/changes/001-a/proposal.md", "draft\n");
    git(&repo, &["init", "-q", "-b", "main"]);
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "init"]);
    let worktree = worktrees.join("repo").join("002-b");
    fs::create_dir_all(worktrees.join("repo")).expect("create the worktree root");
    let worktree_text = worktree.to_string_lossy().into_owned();
    git(
        &repo,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "osq/002-b",
            &worktree_text,
            "main",
        ],
    );
    write(
        &worktree,
        "openspec/changes/002-b/proposal.md",
        "approved\n",
    );
    write(
        &worktree,
        "openspec/changes/002-b/.run/approved",
        "approved\n",
    );
    let stacked = worktrees.join("repo").join(".stacked").join("003-c");
    write(&stacked, "openspec/changes/003-c/proposal.md", "stacked\n");
    (repo, base)
}

/// Proves the feature's name and its commands.
///
/// Covers: rust-export/export-feature-commands
#[test]
fn export_feature_commands() {
    let feature = ExportFeature;
    assert_eq!(feature.name(), "export");
    assert_eq!(
        feature.commands(),
        vec![
            Command::new(
                "export",
                "write everything osq knows about the project as plain files",
                "<folder>",
            )
            .in_group(CommandGroup::SetupAndRunning)
            .with_argument("<folder>", "a new or empty folder to write to"),
            Command::new(
                "import",
                "copy the project's state files into a new database",
                "",
            )
            .in_group(CommandGroup::SetupAndRunning),
        ]
    );
}

/// Proves each row of the argument errors table writes nothing.
///
/// Covers: rust-export/export-argument-errors
#[test]
fn export_argument_errors() {
    let rows: [(&str, &[&str], &str); 4] = [
        ("export", &[], "usage of export: expected <folder>"),
        ("export", &["a", "b"], "usage of export: expected <folder>"),
        ("import", &["a"], "usage of import: expected no arguments"),
        ("move", &[], "unknown command: move"),
    ];
    for (index, (command, args, expected)) in rows.iter().enumerate() {
        let root = scratch(&format!("argument-errors-{index}"));
        let args = args.iter().map(|arg| (*arg).to_owned()).collect();
        let invocation = Invocation::new(&root, *command, args);
        let error = ExportFeature
            .run(&invocation)
            .expect_err("the invocation is refused");
        assert_eq!(error.to_string(), *expected, "row {index}");
        assert!(tree(&root).is_empty(), "row {index} writes nothing");
    }
}

/// Proves a project's changes and records export at their paths.
///
/// Covers: rust-export/a-project-exported
#[test]
fn a_project_exported() {
    let root = project("a_project_exported");
    let before = tree(&root);
    let output = run(&root, &["out/copy"]).expect("the project exports");
    assert_eq!(output.text, "Exported 3 changes and 6 files to out/copy\n");
    assert_eq!(tree(&root.join("out/copy")), expected_project_export());
    let mut after = tree(&root);
    after.retain(|path, _| !path.starts_with("out/copy/"));
    assert_eq!(after, before, "the project is unchanged");
}

/// Proves exporting an exported folder gives the same files again.
///
/// Covers: rust-export/an-export-exported-again
#[test]
fn an_export_exported_again() {
    let root = project("an_export_exported_again");
    run(&root, &["out/copy"]).expect("the project exports");
    let exported = root.join("out/copy");
    let output = run(&exported, &["../second"]).expect("the export exports");
    assert_eq!(output.text, "Exported 3 changes and 6 files to ../second\n");
    let second = exported.join("../second");
    assert_eq!(tree(&exported), tree(&second));
}

/// Proves used, file and impossible folder paths are refused without writes.
///
/// Covers: rust-export/a-used-folder
#[test]
fn a_used_folder() {
    let root = scratch("used_folder_nonempty");
    write(&root, "out/file.txt", "kept\n");
    let before = tree(&root);
    let error = failed_message(run(&root, &["out"]).expect_err("a used folder is refused"));
    assert_eq!(error, "out is not empty; name a new folder");
    assert_eq!(tree(&root), before, "nothing is written");

    let root = scratch("used_folder_file");
    write(&root, "out", "file\n");
    let before = tree(&root);
    let error = failed_message(run(&root, &["out"]).expect_err("a file is refused"));
    assert_eq!(error, "cannot use out: not a folder");
    assert_eq!(tree(&root), before, "nothing is written");

    let root = scratch("used_folder_inside_file");
    write(&root, "out", "file\n");
    let before = tree(&root);
    let error =
        failed_message(run(&root, &["out/inner"]).expect_err("a path in a file is refused"));
    assert!(error.starts_with("cannot use out/inner: "), "{error}");
    assert_eq!(tree(&root), before, "nothing is written");

    let root = scratch("used_folder_new");
    write(&root, "openspec/queue.md", "queue\n");
    let output = run(&root, &["new"]).expect("a new folder is used");
    assert_eq!(output.text, "Exported 0 changes and 1 file to new\n");
    assert_eq!(
        tree(&root.join("new")),
        one("openspec/queue.md", b"queue\n")
    );
}

/// Proves an empty folder is accepted and the singular and zero counts.
///
/// Covers: rust-export/a-used-folder
#[test]
fn empty_folder_and_singular_counts() {
    let root = scratch("used_folder_empty");
    write(&root, "openspec/changes/001-a/proposal.md", "one\n");
    fs::create_dir_all(root.join("empty")).expect("create the empty folder");
    let output = run(&root, &["empty"]).expect("an empty folder is used");
    assert_eq!(output.text, "Exported 1 change and 1 file to empty\n");
    assert_eq!(
        tree(&root.join("empty")),
        one("openspec/changes/001-a/proposal.md", b"one\n")
    );

    let root = scratch("used_folder_no_files");
    let output = run(&root, &["new"]).expect("an empty project exports");
    assert_eq!(output.text, "Exported 0 changes and 0 files to new\n");
    assert!(tree(&root.join("new")).is_empty());
}

/// Proves a broken link in a change stops the export with a read error.
///
/// Covers: rust-export/a-change-that-cannot-be-read
#[cfg(unix)]
#[test]
fn a_change_that_cannot_be_read() {
    let root = scratch("a_change_that_cannot_be_read");
    let link = root.join("openspec/changes/001-a/tasks.md");
    fs::create_dir_all(link.parent().expect("the link has a parent"))
        .expect("create the change folder");
    std::os::unix::fs::symlink("nowhere", &link).expect("create the broken link");
    let error = failed_message(run(&root, &["out"]).expect_err("the broken link stops export"));
    assert!(error.starts_with("cannot read "), "{error}");
    assert!(
        error.contains(&link.display().to_string()),
        "the error names the link: {error}"
    );
}

/// Proves changes in the checkout, worktrees and stacked approvals export.
///
/// Covers: rust-export/changes-in-other-trees
#[test]
fn changes_in_other_trees() {
    let (repo, base) = tree_repository("changes_in_other_trees");
    let output = run(&repo, &["../out"]).expect("the tree changes export");
    assert_eq!(output.text, "Exported 3 changes and 4 files to ../out\n");
    let entries: [(&str, &[u8]); 4] = [
        ("openspec/changes/001-a/proposal.md", b"draft\n"),
        ("openspec/changes/002-b/.run/approved", b"approved\n"),
        ("openspec/changes/002-b/proposal.md", b"approved\n"),
        ("openspec/changes/003-c/proposal.md", b"stacked\n"),
    ];
    let expected: BTreeMap<String, Vec<u8>> = entries
        .into_iter()
        .map(|(path, bytes)| (path.to_owned(), bytes.to_vec()))
        .collect();
    assert_eq!(tree(&base.join("out")), expected);
}

/// Proves an unwritable target fails with the write error.
///
/// Covers: rust-export/a-project-exported
#[cfg(unix)]
#[test]
fn a_file_that_cannot_be_written() {
    use std::os::unix::fs::PermissionsExt;
    let root = scratch("a_file_that_cannot_be_written");
    write(&root, "openspec/queue.md", "queue\n");
    let target = root.join("out");
    fs::create_dir(&target).expect("create the target folder");
    fs::set_permissions(&target, fs::Permissions::from_mode(0o500))
        .expect("make the target read only");
    let result = run(&root, &["out"]);
    fs::set_permissions(&target, fs::Permissions::from_mode(0o755))
        .expect("restore the target's mode");
    let error = failed_message(result.expect_err("an unwritable folder fails"));
    let queue = target.join("openspec/queue.md");
    assert!(
        error.starts_with(&format!("cannot write {}: ", queue.display())),
        "{error}"
    );
}
