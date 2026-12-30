//! The change nodes of the graph document.
//!
//! Implements: rust-show/graph-changes

use std::fs;
use std::path::Path;

use osq_core::{FeatureError, TaskStatus};
use osq_kernel_specs::read_proposal;
use osq_kernel_storage::{ChangeEntry, ChangeTimes, Location, read_change_times, read_planner};

use crate::document;
use crate::document::value::{optional_number, optional_string, unsigned};
use crate::facts::Facts;
use crate::json::{Value, location, task_status};
use crate::lookup::Found;
use crate::model::{self, Change, NextStep, Task};

use super::activity;

/// The proposal fields a graph node and its edges read.
pub(super) struct ProposalFields {
    /// The trimmed title, empty without one or when it does not read.
    pub(super) title: String,
    /// The dependency ids, numeric ones padded as proposals read them.
    pub(super) depends_on: Vec<String>,
    /// The read capability names.
    pub(super) reads: Vec<String>,
}

/// Reads a proposal's fields, falling back to empty fields when it fails.
pub(super) fn proposal_fields(folder: &Path) -> ProposalFields {
    match read_proposal(&folder.join("proposal.md")) {
        Ok(proposal) => ProposalFields {
            title: proposal.title,
            depends_on: proposal.depends_on,
            reads: proposal.reads,
        },
        Err(_) => ProposalFields {
            title: String::new(),
            depends_on: Vec::new(),
            reads: Vec::new(),
        },
    }
}

/// Builds one change node.
///
/// # Errors
///
/// Returns [`FeatureError::failed`] when the change's land facts cannot be read.
pub(super) fn node(
    facts: &Facts,
    entry: &ChangeEntry,
    main_landed: &[String],
    proposal: &ProposalFields,
) -> Result<Value, FeatureError> {
    let change = read_change(facts, entry, main_landed)?;
    let (title, next, tasks) = match change {
        Some(change) => {
            let title = document::title(&change);
            let next = graph_next(change.next.as_ref());
            (title, next, change.tasks)
        }
        None => (
            fallback_title(entry, proposal),
            Value::Null,
            fallback_tasks(entry),
        ),
    };
    Ok(node_value(entry, &title, next, &tasks))
}

/// Builds the change object once its title, next step and tasks are read.
fn node_value(entry: &ChangeEntry, title: &str, next: Value, tasks: &[Task]) -> Value {
    let times = read_change_times(&entry.path);
    let activity = activity::read(&entry.path);
    let task_states: Vec<Value> = tasks
        .iter()
        .map(|task| Value::string(task_status(task.state_status)))
        .collect();
    let done = tasks
        .iter()
        .filter(|task| task.state_status == TaskStatus::Done)
        .count();
    Value::object(vec![
        ("kind", Value::string("change")),
        ("folderKey", Value::string(entry.folder.clone())),
        ("id", optional_number(document::numeric_id(&entry.folder))),
        ("slug", Value::string(document::slug(&entry.folder))),
        ("title", Value::string(title)),
        ("state", Value::string(location(entry.location))),
        ("created", optional_string(times.created.as_deref())),
        ("approved", optional_string(times.approved.as_deref())),
        ("landed", landed_value(entry.location, &times)),
        (
            "rejection",
            document::rejection_value(entry.location, &entry.path),
        ),
        (
            "planner",
            optional_string(read_planner(&entry.path).as_deref()),
        ),
        ("taskCount", count(tasks.len())),
        ("doneCount", count(done)),
        ("taskStates", Value::Array(task_states)),
        ("nextStep", next),
        ("autoSteer", Value::Null),
        ("attempts", Value::number(unsigned(activity.attempts))),
        ("execution", activity.execution),
        ("planning", activity.planning),
    ])
}

/// Reads the full model only when an archived node needs it or the project
/// has no git to say the archive landed.
// equivalent mutant: always reading the full model only changes the speed, since the fallback builds the same node.
#[cfg_attr(docsrs, mutants::skip)]
fn needs_model(entry: &ChangeEntry, main_landed: &[String]) -> bool {
    if entry.location != Location::Archived {
        return true;
    }
    let marked = ["dead", "regressed"].iter().any(|kind| {
        let dir = entry.path.join(".run").join(kind);
        fs::read_dir(dir).is_ok_and(|entries| {
            entries
                .flatten()
                .any(|entry| entry.file_name().to_string_lossy().ends_with(".md"))
        })
    });
    !main_landed.contains(&entry.folder) || marked
}

/// Reads one change's full model when its node needs it.
fn read_change(
    facts: &Facts,
    entry: &ChangeEntry,
    main_landed: &[String],
) -> Result<Option<Change>, FeatureError> {
    if !needs_model(entry, main_landed) {
        return Ok(None);
    }
    let found = Found {
        folder: entry.folder.clone(),
        path: entry.path.clone(),
        location: entry.location,
    };
    let land = facts.land(&found).map_err(super::as_graph_failure)?;
    Ok(model::read(&found, facts, land.as_ref()).ok())
}

/// The fallback title of a node whose proposal does not read.
fn fallback_title(entry: &ChangeEntry, proposal: &ProposalFields) -> String {
    if proposal.title.is_empty() {
        entry.folder.clone()
    } else {
        proposal.title.clone()
    }
}

/// Reads a node's task states when its full model could not be read.
fn fallback_tasks(entry: &ChangeEntry) -> Vec<Task> {
    model::tasks(&entry.path).unwrap_or_default()
}

/// The graph next step, null for a landed or rejected change.
fn graph_next(next: Option<&NextStep>) -> Value {
    match next {
        Some(step) if step.state() == "landed" => Value::Null,
        _ => document::next_value(next),
    }
}

/// The archived change's archiving time, or null for another change.
fn landed_value(location: Location, times: &ChangeTimes) -> Value {
    if location == Location::Archived {
        optional_string(times.archived.as_deref())
    } else {
        Value::Null
    }
}

/// A count as a graph JSON number.
fn count(value: usize) -> Value {
    Value::number(unsigned(u64::try_from(value).unwrap_or(u64::MAX)))
}
