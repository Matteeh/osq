//! The before/after git snapshots and the task's scope audit.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use osq_core::FeatureError;
use osq_core::event::DeadReason;
use osq_core::scope::audit_scope;
use osq_core::scope::{ChangedPath, DisallowReason, Disallowed, LockRule, PathChange, ScopeAudit};
use osq_kernel_config::Timeouts;
use osq_kernel_specs::TaskFile;
use osq_kernel_storage::{ChangeEntry, ChangeState, EventStream, StateRecord, write_durable};
use osq_kernel_vcs::{GitVcs, StatusEntry, Vcs};
use sha2::{Digest, Sha256};

use super::{dead, events};

/// A change folder no status path can match, so the commit counts only scope
/// paths and the records it names itself.
const NO_CHANGE_FOLDER: &str = "\u{0}";

/// One status entry's code and the hash of the file's bytes, or none when missing.
pub(crate) type Snapshot = BTreeMap<String, (String, Option<String>)>;

/// The folder holding a task's output files.
///
/// Implements: rust-run/task-output-files
fn output_folder(folder: &Path) -> PathBuf {
    ChangeState::at(folder).output_folder()
}

/// The `.run/output/<task>.before.json` name two failure messages spell.
///
/// Implements: rust-run/task-output-files
pub(crate) fn before_name(task: &str) -> String {
    output_folder(Path::new(""))
        .join(format!("{task}.before.json"))
        .to_string_lossy()
        .into_owned()
}

/// The stem of a task's output files.
///
/// Implements: rust-run/task-output-files
pub(crate) fn output_stem(folder: &Path, task: &str) -> PathBuf {
    output_folder(folder).join(task)
}

/// One task's output file with `suffix` after its number.
///
/// Implements: rust-run/task-output-files
fn output_file(folder: &Path, task: &str, suffix: &str) -> PathBuf {
    output_folder(folder).join(format!("{task}.{suffix}"))
}

/// The four output files one task has while it runs.
///
/// Implements: rust-run/task-output-files
fn output_files(folder: &Path, task: &str) -> [PathBuf; 4] {
    [
        output_file(folder, task, "jsonl"),
        output_file(folder, task, "stderr"),
        output_file(folder, task, "exit"),
        output_file(folder, task, "before.json"),
    ]
}

/// Creates the output folder with its `.gitignore` and removes the task's old
/// output files.
///
/// # Errors
///
/// Returns a `Failed` error when the output folder, its `.gitignore` or the
/// old files cannot be written or removed.
///
/// Implements: rust-run/task-output-files
pub(crate) fn prepare_output(folder: &Path, task: &str) -> Result<(), FeatureError> {
    let dir = output_folder(folder);
    fs::create_dir_all(&dir).map_err(|error| failed(error.to_string()))?;
    let gitignore = dir.join(".gitignore");
    if !gitignore.exists() {
        fs::write(&gitignore, "*\n").map_err(|error| failed(error.to_string()))?;
    }
    remove_output(folder, task);
    Ok(())
}

/// Removes the task's output files, failing nothing.
///
/// Implements: rust-run/task-output-files
pub(crate) fn remove_output(folder: &Path, task: &str) {
    for path in output_files(folder, task) {
        let _ = fs::remove_file(path);
    }
}

/// Writes the before snapshot to the task's `.before.json` file.
///
/// # Errors
///
/// Returns a `Failed` error when the output folder or the snapshot file
/// cannot be created or written.
///
/// Implements: rust-run/task-output-files
pub(crate) fn write_before(
    folder: &Path,
    task: &str,
    snapshot: &Snapshot,
) -> Result<(), FeatureError> {
    let dir = output_folder(folder);
    fs::create_dir_all(&dir).map_err(|error| failed(error.to_string()))?;
    let path = output_file(folder, task, "before.json");
    let bytes =
        serde_json::to_vec(&before_json(snapshot)).map_err(|error| failed(error.to_string()))?;
    write_durable(&path, &bytes).map_err(|error| failed(error.to_string()))
}

/// Reads the before snapshot back from the task's `.before.json` file.
///
/// Implements: rust-run/task-output-files
pub(crate) fn read_before(folder: &Path, task: &str) -> Option<Snapshot> {
    let text = fs::read_to_string(output_file(folder, task, "before.json")).ok()?;
    let value = serde_json::from_str(&text).ok()?;
    snapshot_from_json(&value)
}

/// Builds the JSON object a before snapshot is written as.
///
/// Implements: rust-run/task-output-files
fn before_json(snapshot: &Snapshot) -> serde_json::Value {
    let entries = snapshot
        .iter()
        .map(|(path, (code, hash))| {
            let hash = hash.as_ref().map_or(serde_json::Value::Null, |hash| {
                serde_json::Value::String(hash.clone())
            });
            let state =
                serde_json::Value::Array(vec![serde_json::Value::String(code.clone()), hash]);
            (path.clone(), state)
        })
        .collect();
    serde_json::Value::Object(entries)
}

/// Reads the before snapshot from its JSON object, or gives none for other text.
///
/// Implements: rust-run/task-output-files
fn snapshot_from_json(value: &serde_json::Value) -> Option<Snapshot> {
    let object = value.as_object()?;
    let mut snapshot = BTreeMap::new();
    for (path, value) in object {
        let state = value.as_array()?;
        let code = state.first()?.as_str()?.to_owned();
        let hash = match state.get(1)? {
            serde_json::Value::Null => None,
            value => Some(value.as_str()?.to_owned()),
        };
        snapshot.insert(path.clone(), (code, hash));
    }
    Some(snapshot)
}

/// Reads git status and hashes every listed file.
///
/// # Errors
///
/// Returns a `Failed` error when git status cannot be read.
///
/// Implements: rust-run/run-scope-audit
pub(crate) fn snapshot(root: &Path, timeouts: &Timeouts) -> Result<Snapshot, FeatureError> {
    let entries = GitVcs::new(root)
        .with_timeouts(timeouts)
        .status()
        .map_err(|error| failed(error.to_string()))?;
    let mut snapshot = BTreeMap::new();
    for entry in entries {
        snapshot.insert(entry.path.clone(), state_of(root, &entry));
    }
    Ok(snapshot)
}

/// Reads one status entry's code and file hash.
fn state_of(root: &Path, entry: &StatusEntry) -> (String, Option<String>) {
    let path = root.join(&entry.path);
    let hash = fs::read(path).ok().map(|bytes| digest(&bytes));
    (entry.code.clone(), hash)
}

/// Hashes one file's bytes with SHA-256, as lowercase hex.
fn digest(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    let digest = Sha256::digest(bytes);
    digest
        .iter()
        .fold(String::with_capacity(64), |mut hex, byte| {
            write!(hex, "{byte:02x}").expect("writing to a String succeeds");
            hex
        })
}

/// Gives every path whose status code or file hash changed.
///
/// Implements: rust-run/run-scope-audit
#[must_use]
pub(crate) fn changed(before: &Snapshot, after: &Snapshot) -> Vec<ChangedPath> {
    let paths: BTreeSet<&String> = before.keys().chain(after.keys()).collect();
    paths
        .into_iter()
        .filter_map(|path| {
            let old = before.get(path);
            let new = after.get(path);
            if old == new {
                return None;
            }
            Some(ChangedPath {
                path: path.clone(),
                change: change_of(old, new),
            })
        })
        .collect()
}

/// Classifies one changed path as added, deleted or modified.
fn change_of(
    old: Option<&(String, Option<String>)>,
    new: Option<&(String, Option<String>)>,
) -> PathChange {
    match (old, new) {
        (_, None | Some((_, None))) => PathChange::Deleted,
        (None, Some((code, _))) if code == "??" || code.starts_with('A') => PathChange::Added,
        _ => PathChange::Modified,
    }
}

/// Audits the changed paths and kills the task on a violation.
///
/// # Errors
///
/// Returns a `Failed` error after recording a dead marker and event when a path
/// is outside the scope or a frozen test changed.
///
/// Implements: rust-run/run-scope-audit
/// Implements: rust-run/dead-task-commit
pub(crate) fn audit(
    root: &Path,
    entry: &ChangeEntry,
    task: &str,
    task_file: &TaskFile,
    changes: Vec<ChangedPath>,
    death: &dead::Death<'_>,
) -> Result<(), FeatureError> {
    let audit = audit_input(root, entry, task_file, changes);
    let disallowed = audit_scope(&audit);
    let outside = outside_files(&disallowed);
    if !outside.is_empty() {
        events::scope_violation(&entry.path, task, outside.clone())?;
        let marker = format!(
            "---\nreason: scope_violation\n---\n{}\n",
            outside.join("\n")
        );
        return dead::kill(
            &entry.path,
            &entry.folder,
            task,
            DeadReason::ScopeViolation,
            &marker,
            death,
        );
    }
    if disallowed.is_empty() {
        return Ok(());
    }
    let list: Vec<String> = disallowed
        .iter()
        .map(|item| {
            let label = if item.reason == DisallowReason::FrozenTestDeleted {
                "deleted"
            } else {
                "modified"
            };
            format!("- {} ({label})", item.path)
        })
        .collect();
    let marker = format!(
        "---\nreason: undeclared_test_change\n---\nPreexisting test files were modified or deleted without both tests.modify: true and an authorizing scope entry:\n{}\n",
        list.join("\n")
    );
    dead::kill(
        &entry.path,
        &entry.folder,
        task,
        DeadReason::UndeclaredTestChange,
        &marker,
        death,
    )
}

/// The audit facts every scope decision shares, for one change folder path.
fn audit_for(
    root: &Path,
    folder: &Path,
    task_file: &TaskFile,
    changes: Vec<ChangedPath>,
) -> ScopeAudit {
    ScopeAudit {
        scope: task_file.scope.clone(),
        tests_modify: task_file.tests_modify,
        change_folder: relative(root, folder),
        test_folders: test_folders(root, &changes),
        lock_rules: lock_rules(),
        changes,
    }
}

/// The audit facts every scope decision shares.
fn audit_input(
    root: &Path,
    entry: &ChangeEntry,
    task_file: &TaskFile,
    changes: Vec<ChangedPath>,
) -> ScopeAudit {
    audit_for(root, &entry.path, task_file, changes)
}

/// Every path the scope audit disallows for `changes` in `folder`, sorted.
///
/// Implements: rust-run/restore-from-the-dead-patch
pub(crate) fn disallowed(
    root: &Path,
    folder: &Path,
    task_file: &TaskFile,
    changes: Vec<ChangedPath>,
) -> Vec<String> {
    let audit = audit_for(root, folder, task_file, changes);
    let paths: BTreeSet<String> = audit_scope(&audit)
        .into_iter()
        .map(|item| item.path)
        .collect();
    paths.into_iter().collect()
}

/// Every path a verified task's commit holds, relative to `root`, sorted and
/// without repeats: the status paths the scope audit allows, each untracked
/// test file, and whichever records exist.
///
/// Implements: rust-run/verified-task-commit
pub(crate) fn commit_paths(
    root: &Path,
    entry: &ChangeEntry,
    task: &str,
    task_file: &TaskFile,
    status: &[StatusEntry],
) -> Vec<String> {
    let changes = status_changes(status);
    let mut audit = audit_input(root, entry, task_file, changes);
    NO_CHANGE_FOLDER.clone_into(&mut audit.change_folder);
    let outside: BTreeSet<String> = audit_scope(&audit)
        .into_iter()
        .filter(|item| item.reason == DisallowReason::OutsideScope)
        .map(|item| item.path)
        .collect();
    let mut selected = BTreeSet::new();
    for item in status {
        let candidates = std::iter::once(&item.path).chain(item.from.iter());
        for candidate in candidates {
            if !outside.contains(candidate) {
                selected.insert(candidate.clone());
            }
        }
        if item.code == "??"
            && audit
                .test_folders
                .iter()
                .any(|folder| at_or_under(&item.path, folder))
        {
            selected.insert(item.path.clone());
        }
    }
    let change = relative(root, &entry.path);
    for record in records(&change, task) {
        if root.join(&record).exists() {
            selected.insert(record);
        }
    }
    selected.into_iter().collect()
}

/// Each status entry's path, typed as a change for the scope audit.
fn status_changes(status: &[StatusEntry]) -> Vec<ChangedPath> {
    status
        .iter()
        .map(|item| ChangedPath {
            path: item.path.clone(),
            change: change_of_code(&item.code),
        })
        .collect()
}

/// How one porcelain code changed its path.
fn change_of_code(code: &str) -> PathChange {
    if code == "??" {
        PathChange::Added
    } else if code.contains('D') {
        PathChange::Deleted
    } else {
        PathChange::Modified
    }
}

/// The four records a verified task commits when they exist.
fn records(change: &str, task: &str) -> [String; 4] {
    [
        StateRecord::Done(task).path_in(change),
        StateRecord::Result(task).path_in(change),
        EventStream::Task(task).path_in(change),
        format!("{change}/tasks.md"),
    ]
}

/// The numeric tasks whose record at `change` status lists as untracked or
/// added, picked by `pick`, sorted by task number.
///
/// Implements: rust-run/worktree-checks
/// Implements: rust-run/commit-catch-up
pub(crate) fn pending<'a>(
    status: &'a [StatusEntry],
    change: &str,
    pick: impl Fn(StateRecord<'a>) -> Option<&'a str>,
) -> Vec<String> {
    let prefix = format!("{change}/");
    let mut tasks = BTreeSet::new();
    for entry in status {
        if entry.code != "??" && !entry.code.starts_with('A') {
            continue;
        }
        let Some(rest) = entry.path.strip_prefix(&prefix) else {
            continue;
        };
        let Some(record) = StateRecord::at(rest) else {
            continue;
        };
        let Some(task) = pick(record) else {
            continue;
        };
        if !task.is_empty() && task.bytes().all(|byte| byte.is_ascii_digit()) {
            tasks.insert(task.to_owned());
        }
    }
    let mut tasks: Vec<String> = tasks.into_iter().collect();
    tasks.sort_by_key(|task| task.parse::<u128>().unwrap_or(u128::MAX));
    tasks
}

/// Whether `path` equals `folder` or lies under it.
fn at_or_under(path: &str, folder: &str) -> bool {
    path == folder
        || path
            .strip_prefix(folder)
            .is_some_and(|rest| rest.starts_with('/'))
}

/// The sorted paths whose reason is outside the task's scope.
fn outside_files(disallowed: &[Disallowed]) -> Vec<String> {
    disallowed
        .iter()
        .filter(|item| item.reason == DisallowReason::OutsideScope)
        .map(|item| item.path.clone())
        .collect()
}

/// The `tests` and `benches` folders beside each changed path's nearest manifest.
fn test_folders(root: &Path, changes: &[ChangedPath]) -> Vec<String> {
    let mut folders = BTreeSet::new();
    for changed in changes {
        if let Some(manifest) = nearest_manifest(root, &changed.path) {
            folders.insert(join(&manifest, "tests"));
            folders.insert(join(&manifest, "benches"));
        }
    }
    folders.into_iter().collect()
}

/// The nearest folder above a path that holds a `Cargo.toml`.
fn nearest_manifest(root: &Path, path: &str) -> Option<String> {
    let mut folder = Path::new(path).parent();
    while let Some(current) = folder {
        if root.join(current).join("Cargo.toml").is_file() {
            return Some(relative(root, &root.join(current)));
        }
        folder = current.parent();
    }
    None
}

/// Joins two relative POSIX path parts.
fn join(folder: &str, name: &str) -> String {
    if folder.is_empty() {
        name.to_owned()
    } else {
        format!("{folder}/{name}")
    }
}

/// Gives one path relative to the root as a POSIX path.
pub(crate) fn relative(root: &Path, path: &Path) -> String {
    let relative: PathBuf = path
        .strip_prefix(root)
        .map_or_else(|_| path.to_path_buf(), Path::to_path_buf);
    relative.to_string_lossy().replace('\\', "/")
}

/// The lock rules Rust and TypeScript use.
fn lock_rules() -> Vec<LockRule> {
    vec![
        LockRule {
            manifests: vec!["Cargo.toml".to_owned()],
            lock_files: vec!["Cargo.lock".to_owned()],
        },
        LockRule {
            manifests: vec!["package.json".to_owned()],
            lock_files: vec![
                "package-lock.json".to_owned(),
                "pnpm-lock.yaml".to_owned(),
                "yarn.lock".to_owned(),
            ],
        },
    ]
}

/// Builds the failed error for a snapshot that could not be read.
fn failed(message: String) -> FeatureError {
    FeatureError::failed("run", message)
}
