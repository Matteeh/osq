//! What a person can do with one change now.
//!
//! Implements: rust-show/actions-operation
//! Implements: rust-show/offered-actions
//! Implements: rust-show/planner-offer

use std::path::Path;

use osq_core::{FeatureError, TaskStatus};
use osq_kernel_storage::Location;

use crate::facts::{Facts, LandFacts};
use crate::json::{Value, render};
use crate::model::{Change, NextStep};
use crate::source;

/// One action offered for a change.
struct Action {
    /// The action's verb.
    verb: &'static str,
    /// The whole command the action stands for.
    command: String,
    /// The retry target, or `None` for another verb.
    target: Option<String>,
}

impl Action {
    /// The action as its document object.
    fn value(&self) -> Value {
        let target = self
            .target
            .as_ref()
            .map_or(Value::Null, |target| Value::string(target.clone()));
        Value::object(vec![
            ("verb", Value::string(self.verb)),
            ("command", Value::string(self.command.clone())),
            ("target", target),
        ])
    }
}

/// Builds the actions document of the change a selector names.
///
/// # Errors
///
/// Returns [`FeatureError::not_found`] or [`FeatureError::conflict`] when the
/// selector matches no change or several, and [`FeatureError::failed`] when
/// the project or change cannot be read.
///
/// Implements: rust-show/actions-operation
pub(crate) fn document(root: &Path, selector: &str) -> Result<serde_json::Value, FeatureError> {
    let source = source::load(root, selector, "actions")?;
    let value = build(&source.facts, &source.change, source.land.as_ref());
    let text = render(&value);
    serde_json::from_str(&text).map_err(|error| FeatureError::failed("actions", error.to_string()))
}

/// Builds the actions document object from the model and land facts.
fn build(facts: &Facts, change: &Change, land: Option<&LandFacts>) -> Value {
    let actions = change
        .next
        .as_ref()
        .map_or_else(Vec::new, |next| offered(facts, change, land, next));
    let manual: Vec<String> = change
        .next
        .as_ref()
        .and_then(|next| manual_command(next, &actions))
        .into_iter()
        .map(ToOwned::to_owned)
        .collect();
    Value::object(vec![
        ("folderKey", Value::string(change.folder.clone())),
        (
            "actions",
            Value::Array(actions.iter().map(Action::value).collect()),
        ),
        ("manual", Value::strings(&manual)),
    ])
}

/// Lists the actions a change with a next step offers, in order.
fn offered(
    facts: &Facts,
    change: &Change,
    land: Option<&LandFacts>,
    next: &NextStep,
) -> Vec<Action> {
    let id = &change.id;
    let mut actions = Vec::new();
    if next.state() == "ready-for-approval" {
        actions.push(Action {
            verb: "approve",
            command: format!("osq approve {id}"),
            target: None,
        });
    }
    let needs_steering = next
        .detail()
        .is_some_and(|detail| detail.starts_with("needs steering"));
    if !needs_steering {
        halt_actions(&mut actions, change, facts);
    }
    if actions.is_empty()
        && facts.vcs_enabled()
        && !needs_steering
        && archived_on_unlanded_branch(change, land)
    {
        actions.push(Action {
            verb: "land",
            command: format!("osq land {id}"),
            target: None,
        });
    }
    if planner_can_start(facts, change, next) {
        actions.push(Action {
            verb: "plan",
            command: format!("osq plan {id} --run"),
            target: None,
        });
    }
    actions
}

/// Lists the retry and reject actions of a halted change.
fn halt_actions(actions: &mut Vec<Action>, change: &Change, facts: &Facts) {
    let id = &change.id;
    match change.location {
        Location::Active => {
            if change.regression_reason.is_some() {
                actions.push(retry(id, "change"));
                actions.push(Action {
                    verb: "reject",
                    command: format!("osq reject {id} --reason <text>"),
                    target: None,
                });
            }
            for task in &change.tasks {
                if matches!(task.status, TaskStatus::Dead | TaskStatus::Regressed) {
                    actions.push(retry(id, &task.number));
                }
            }
        }
        Location::Archived => {
            if facts.vcs_enabled() && change.regression_reason.as_deref() == Some("commit_failed") {
                actions.push(retry(id, "change"));
            }
        }
        Location::Rejected => {}
    }
}

/// Builds one retry action with its target.
fn retry(id: &str, target: &str) -> Action {
    Action {
        verb: "retry",
        command: format!("osq retry {id} {target}"),
        target: Some(target.to_owned()),
    }
}

/// Whether an archived change sits on an unlanded branch of its own.
fn archived_on_unlanded_branch(change: &Change, land: Option<&LandFacts>) -> bool {
    change.location == Location::Archived && land.is_some_and(|land| land.main_commits.is_some())
}

/// Whether `osq plan <id> --run` would start a planner for the change.
fn planner_can_start(facts: &Facts, change: &Change, next: &NextStep) -> bool {
    facts.vcs_enabled()
        && facts.planner_can_run()
        && change.location == Location::Active
        && matches!(next.state(), "unplanned" | "ready-for-approval")
        && change.path.join("plan-prompt.md").is_file()
}

/// The command a person runs by hand, when the next step's is not an action.
fn manual_command<'a>(next: &'a NextStep, actions: &[Action]) -> Option<&'a str> {
    let command = next.command()?;
    let listed = actions.iter().any(|action| action.command == command);
    if listed || command.starts_with("osq show ") || command.starts_with("osq land ") {
        None
    } else {
        Some(command)
    }
}
