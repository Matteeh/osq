//! Reading the facts a change folder gives the notice rules.

use crate::markdown::Delta;
use crate::owners::scope_files;
use crate::{parse_delta, parse_frontmatter, parse_task_file};
use std::fs;
use std::path::{Path, PathBuf};

/// The proposal facts the notice rules read.
pub(super) struct Proposal {
    /// The proposal body after its frontmatter.
    pub(super) body: String,
    /// The proposal's declared `creates` names.
    pub(super) declared: Vec<String>,
}

/// One task's resolved scope and test settings.
pub(super) struct Task {
    /// The task number from its file name.
    pub(super) number: String,
    /// The resolved project-relative paths, including a missing exact entry.
    pub(super) paths: Vec<String>,
    /// The resolved paths that name an existing regular file.
    pub(super) existing: Vec<String>,
    /// Whether the task may change preexisting tests.
    pub(super) tests_modify: bool,
}

/// One capability's parsed delta spec.
pub(super) struct ChangeDelta {
    /// The capability folder's name.
    pub(super) name: String,
    /// The delta parsed from its `spec.md`.
    pub(super) delta: Delta,
}

/// Everything the notice rules read from one change folder.
pub(super) struct Facts {
    /// The proposal, or none when it does not read or parse.
    pub(super) proposal: Option<Proposal>,
    /// The tasks that parse, in task-number order.
    pub(super) tasks: Vec<Task>,
    /// The deltas that read, in capability name order.
    pub(super) deltas: Vec<ChangeDelta>,
}

/// Reads one change folder's proposal, tasks and deltas.
pub(super) fn read(project_root: &Path, folder: &Path) -> Facts {
    Facts {
        proposal: read_proposal(folder),
        tasks: read_tasks(project_root, folder),
        deltas: read_deltas(folder),
    }
}

/// Reads the proposal, falling back to `spec.md` when it does not read.
fn read_proposal(folder: &Path) -> Option<Proposal> {
    let text = fs::read_to_string(folder.join("proposal.md"))
        .or_else(|_| fs::read_to_string(folder.join("spec.md")))
        .ok()?;
    let frontmatter = parse_frontmatter(&text).ok()?;
    let declared = super::capability::declared_creates(&frontmatter.data);
    Some(Proposal {
        body: frontmatter.body,
        declared,
    })
}

/// Reads the task files that parse, in task-number order.
fn read_tasks(project_root: &Path, folder: &Path) -> Vec<Task> {
    let mut tasks = Vec::new();
    for (number, path) in task_files(folder) {
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        let Ok(parsed) = parse_task_file(&text) else {
            continue;
        };
        let paths = resolved_scope(project_root, &parsed.scope);
        let existing = paths
            .iter()
            .filter(|path| project_root.join(path.as_str()).is_file())
            .cloned()
            .collect();
        tasks.push(Task {
            number,
            paths,
            existing,
            tests_modify: parsed.tests_modify,
        });
    }
    tasks
}

/// The task files under `tasks`, ordered by task number.
fn task_files(folder: &Path) -> Vec<(String, PathBuf)> {
    let Ok(entries) = fs::read_dir(folder.join("tasks")) else {
        return Vec::new();
    };
    let mut files: Vec<(String, PathBuf)> = entries
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            let number = name.strip_suffix(".md")?.to_owned();
            Some((number, entry.path()))
        })
        .collect();
    files.sort_by(|left, right| compare_task_numbers(&left.0, &right.0));
    files
}

/// Compares task numbers by their leading integer, then by text.
fn compare_task_numbers(left: &str, right: &str) -> std::cmp::Ordering {
    match (leading_number(left), leading_number(right)) {
        (Some(left_number), Some(right_number)) => {
            left_number.cmp(&right_number).then_with(|| left.cmp(right))
        }
        _ => left.cmp(right),
    }
}

/// The integer a task number leads with.
fn leading_number(text: &str) -> Option<u128> {
    let digits: String = text.chars().take_while(char::is_ascii_digit).collect();
    if digits.is_empty() {
        None
    } else {
        digits.parse().ok()
    }
}

/// Reads the delta specs that read, in capability name order.
fn read_deltas(folder: &Path) -> Vec<ChangeDelta> {
    let directory = folder.join("specs");
    let Ok(entries) = fs::read_dir(directory) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect();
    names.sort();
    let mut deltas = Vec::new();
    for name in names {
        let path = folder.join("specs").join(&name).join("spec.md");
        let Ok(text) = fs::read_to_string(path) else {
            continue;
        };
        deltas.push(ChangeDelta {
            name,
            delta: parse_delta(&text),
        });
    }
    deltas
}

/// Resolves a task's scope entries to project-relative paths.
///
/// Implements: rust-specs/resolved-scope
#[must_use]
pub fn resolved_scope(project_root: &Path, scope: &[String]) -> Vec<String> {
    scope_files(project_root, scope)
        .into_iter()
        .filter(|path| !is_pattern(path) || project_root.join(path).is_file())
        .collect()
}

/// True when a normalized scope entry is a pattern or a trailing directory.
fn is_pattern(entry: &str) -> bool {
    entry.contains(['*', '?']) || entry.ends_with('/')
}

/// True for `tests` and every path under the root's `tests/` folder.
///
/// Implements: rust-specs/resolved-scope
#[must_use]
pub fn is_frozen_test(path: &str) -> bool {
    path == "tests" || path.starts_with("tests/")
}
