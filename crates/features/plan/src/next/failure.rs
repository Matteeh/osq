//! Reading the active failures and ordering them for refusals and the prompt.

use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use osq_kernel_storage::ChangeSnapshot;

use super::red;
use crate::queue::{Groups, change_id};

/// One active change folder that names a queue item.
pub(super) struct ActiveChange {
    /// The change folder itself.
    pub(super) path: PathBuf,
    /// The change folder's name.
    pub(super) name: String,
    /// The trimmed queue item its brief names.
    pub(super) slug: String,
    /// The folder's snapshot.
    pub(super) snapshot: ChangeSnapshot,
}

/// One active failure, ready to print.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Failure {
    /// The change folder's leading digits, or its whole name.
    pub(super) change_id: String,
    /// The failed target: a task number or `change`.
    pub(super) target: String,
    /// Why it failed.
    pub(super) reason: String,
    /// The queue item the failing change's brief names.
    pub(super) slug: String,
    /// Whether it shows a red default branch.
    pub(super) red: bool,
}

impl Failure {
    /// One failure line, indented as a refusal lists it.
    pub(super) fn line(&self, prefix: &str) -> String {
        format!(
            "{prefix}{} {} ({}): osq retry {} {}",
            self.change_id, self.target, self.reason, self.change_id, self.target
        )
    }
}

/// Reads every active change folder that holds a proposal or a spec.
pub(super) fn changes(groups: &BTreeMap<String, Groups>) -> Vec<ActiveChange> {
    let mut changes = Vec::new();
    for folder in groups.values().flat_map(|groups| &groups.active) {
        if !folder.entry.path.join("proposal.md").is_file()
            && !folder.entry.path.join("spec.md").is_file()
        {
            continue;
        }
        if let Ok(snapshot) = osq_kernel_storage::read_change(&folder.entry) {
            changes.push(ActiveChange {
                path: folder.entry.path.clone(),
                name: folder.entry.folder.clone(),
                slug: folder.item.clone(),
                snapshot,
            });
        }
    }
    changes
}

/// Reads every active failure and orders them.
pub(super) fn read(root: &Path, changes: &[ActiveChange]) -> Vec<Failure> {
    let mut failures = Vec::new();
    for change in changes {
        let id = change_id(&change.name);
        if change.snapshot.change_regressed.is_some() {
            failures.push(failure(root, change, &id, "change", "regressed"));
        }
        for task in &change.snapshot.tasks {
            let target = task.id.to_string();
            if task.markers.regressed.is_some() {
                failures.push(failure(root, change, &id, &target, "regressed"));
            } else if !task.done
                && let Some(dead) = &task.markers.dead
            {
                let reason = if dead.reason.is_empty() {
                    "dead"
                } else {
                    dead.reason.as_str()
                };
                failures.push(failure(root, change, &id, &target, reason));
            }
        }
    }
    failures.sort_by(compare);
    failures
}

/// Builds one failure from its change, target and reason.
fn failure(root: &Path, change: &ActiveChange, id: &str, target: &str, reason: &str) -> Failure {
    Failure {
        change_id: id.to_owned(),
        target: target.to_owned(),
        reason: reason.to_owned(),
        slug: change.slug.clone(),
        red: red::shows(root, change, target),
    }
}

/// Formats a refusal with its header and one line per failure.
pub(super) fn message(header: &str, failures: &[&Failure]) -> String {
    let lines = failures
        .iter()
        .map(|failure| failure.line("  - "))
        .collect::<Vec<_>>()
        .join("\n");
    format!("{header}\n{lines}")
}

/// Builds the `## Active failures` body, or none without a failure.
pub(super) fn prompt_body(failures: &[Failure]) -> Option<String> {
    if failures.is_empty() {
        return None;
    }
    let mut lines = vec![
        "These changes failed and wait for a retry; the item planned here does not need them."
            .to_owned(),
    ];
    lines.extend(failures.iter().map(|failure| failure.line("- ")));
    Some(lines.join("\n"))
}

/// Orders failures by change id, then by target.
fn compare(left: &Failure, right: &Failure) -> Ordering {
    compare_numeric(&left.change_id, &right.change_id)
        .then_with(|| compare_numeric(&left.target, &right.target))
}

/// Compares all-digit text by value and puts it before other text.
fn compare_numeric(left: &str, right: &str) -> Ordering {
    match (number(left), number(right)) {
        (Some(left), Some(right)) => left.cmp(&right),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => left.cmp(right),
    }
}

/// Reads text that is all digits into its value.
fn number(text: &str) -> Option<u128> {
    if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}
