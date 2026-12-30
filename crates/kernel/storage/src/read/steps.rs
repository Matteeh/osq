//! Reading when a change reached each step on its way, and where it stopped.
//!
//! Every time is one osq wrote down; one that was never written stays absent.
//!
//! Implements: rust-storage/step-times

use std::fs;
use std::path::Path;

use serde_json::Value;

use super::document::read_change_times;
use super::task_history::stream::{self, Event};
use super::text::timestamp_ms;

/// When a change reached each step, and every stop on its way.
///
/// Implements: rust-storage/step-times
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StepTimes {
    /// When the plan was last ready or edited before the first approval.
    pub planned: Option<String>,
    /// When a person first approved the plan.
    pub approved: Option<String>,
    /// When the first agent started on a task.
    pub started: Option<String>,
    /// When the last task was done, so only the check of the whole change was left.
    pub built: Option<String>,
    /// When osq archived the change.
    pub archived: Option<String>,
    /// Every task that stopped, in time order.
    pub stops: Vec<TaskStop>,
}

/// One time a task stopped with a failure.
///
/// Implements: rust-storage/step-times
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TaskStop {
    /// The task's number.
    pub task: String,
    /// osq's name for the reason.
    pub reason: String,
    /// When it stopped.
    pub at: String,
}

/// Whether an approval came after the first start, so an earlier one is not known.
fn later(approved: &str, started: Option<&str>) -> bool {
    started
        .and_then(timestamp_ms)
        .is_some_and(|started| timestamp_ms(approved) > Some(started))
}

/// The readable times of one kind of event, in time order.
fn times_of<'a>(
    tasks: &'a [(String, Event)],
    kind: &'a str,
) -> impl DoubleEndedIterator<Item = String> + 'a {
    tasks
        .iter()
        .filter(move |(_, event)| event.kind() == Some(kind))
        .filter_map(|(_, event)| readable(event))
}

/// The first approval a change's own event stream records.
pub(super) struct FirstApproval {
    /// When the person approved.
    pub(super) at: String,
    /// When the plan was last edited before it.
    plan_edited: Option<String>,
}

/// Reads when a change folder reached each step, and where it stopped.
///
/// Implements: rust-storage/step-times
#[must_use]
pub fn read_step_times(folder: &Path) -> StepTimes {
    let times = read_change_times(folder);
    let tasks = task_events(folder);
    let started = times_of(&tasks, "started").next();
    let approved = times
        .approved
        .filter(|approved| !later(approved, started.as_deref()));
    StepTimes {
        planned: approved
            .as_ref()
            .and_then(|approved| planned(folder, approved)),
        approved,
        started,
        built: times_of(&tasks, "done").next_back(),
        archived: times.archived,
        stops: tasks
            .iter()
            .filter_map(|(task, event)| stop(task, event))
            .collect(),
    }
}

/// The time of the first approval that cleared no stop, or `None` without one.
///
/// A later approval names the stop it clears, so it never counts as the first.
pub(super) fn first_approval(folder: &Path) -> Option<FirstApproval> {
    events(&folder.join(".run").join("events").join("change.jsonl"))
        .iter()
        .filter(|event| event.kind() == Some("approved"))
        .filter(|event| event.raw("targets") == Some(&Value::Array(Vec::new())))
        .find_map(|event| {
            Some(FirstApproval {
                at: readable(event)?,
                plan_edited: event.text("planEditedAt").map(str::to_owned),
            })
        })
}

/// When the plan was last edited, else last found ready, before `approved`.
fn planned(folder: &Path, approved: &str) -> Option<String> {
    let edited = first_approval(folder)
        .and_then(|approval| approval.plan_edited)
        .filter(|time| timestamp_ms(time).is_some());
    let approved = timestamp_ms(approved);
    edited.or_else(|| {
        events(&folder.join(".run").join("plan.jsonl"))
            .iter()
            .filter(|event| event.kind() == Some("plan_ready"))
            .filter(|event| event.timestamp_ms() <= approved)
            .filter_map(readable)
            .next_back()
    })
}

/// The stop a `dead` event with a reason and a time records.
fn stop(task: &str, event: &Event) -> Option<TaskStop> {
    if event.kind() != Some("dead") {
        return None;
    }
    Some(TaskStop {
        task: task.to_owned(),
        reason: event.text("reason")?.to_owned(),
        at: readable(event)?,
    })
}

/// Every event of the numbered task streams with its task, in time order.
fn task_events(folder: &Path) -> Vec<(String, Event)> {
    let Ok(files) = fs::read_dir(folder.join(".run").join("events")) else {
        return Vec::new();
    };
    let mut all: Vec<(String, Event)> = files
        .flatten()
        .filter_map(|file| {
            let name = file.file_name().to_string_lossy().into_owned();
            let task = name.strip_suffix(".jsonl")?.to_owned();
            task.parse::<u64>().ok()?;
            Some((task, file.path()))
        })
        .flat_map(|(task, path)| {
            events(&path)
                .into_iter()
                .map(move |event| (task.clone(), event))
        })
        .collect();
    all.sort_by(|(left, first), (right, second)| {
        (first.timestamp_ms(), left).cmp(&(second.timestamp_ms(), right))
    });
    all
}

/// The events of one stream, none when it does not read.
fn events(path: &Path) -> Vec<Event> {
    fs::read_to_string(path)
        .map(|text| stream::parse(&text))
        .unwrap_or_default()
}

/// An event's time as written, or `None` when it does not read as one.
fn readable(event: &Event) -> Option<String> {
    event.timestamp_ms()?;
    event.timestamp_text().map(str::to_owned)
}
