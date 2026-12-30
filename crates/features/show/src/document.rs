//! One change's document for the server's change page.
//!
//! Implements: rust-show/change-document

mod review;
mod task;
pub(crate) mod value;

use std::fs;
use std::path::Path;

use osq_core::event::AutoSteerOutcome;
use osq_core::{FeatureError, NoticeLimits};
use osq_kernel_storage::{
    ChangeEntry, Location, markdown_body, read_plan_run, read_planner, read_rejection,
    timestamp_text,
};

use crate::clock;
use crate::facts::{self, Facts, LandFacts};
use crate::json::{self, Value, location, render};
use crate::lookup::Found;
use crate::model::{self, Change, NextStep};

use self::value::{optional_number, optional_string};

/// Builds the document of the change a selector names.
///
/// # Errors
///
/// Returns [`FeatureError::not_found`] or [`FeatureError::conflict`] when the
/// selector matches no change or several, and [`FeatureError::failed`] when the
/// project or change cannot be read.
///
/// Implements: rust-show/change-document
/// Implements: rust-show/change-operation
pub(crate) fn change(root: &Path, selector: &str) -> Result<serde_json::Value, FeatureError> {
    let facts = facts::read(root).map_err(as_change_failure)?;
    let found = resolve(&facts, selector)?;
    let land = facts.land(&found).map_err(as_change_failure)?;
    let mut change = model::read(&found, &facts, land.as_ref())
        .map_err(|message| FeatureError::failed("change", message))?;
    change.runs_after = facts
        .runs_after(&found, change.approved_hash.is_some())
        .map_err(as_change_failure)?;
    let now_ms = clock::now_ms();
    let document = build(root, &change, land.as_ref(), now_ms, facts.notice_limits());
    let text = render(&document);
    serde_json::from_str(&text).map_err(|error| FeatureError::failed("change", error.to_string()))
}

/// Names a feature failure as the change operation's.
fn as_change_failure(error: FeatureError) -> FeatureError {
    match error {
        FeatureError::Failed { message, .. } => FeatureError::failed("change", message),
        other => other,
    }
}

/// Resolves a selector as TypeScript's `resolveChangeFolder` does.
///
/// Implements: rust-show/change-operation
fn resolve(facts: &Facts, selector: &str) -> Result<Found, FeatureError> {
    let trimmed = selector.trim();
    if trimmed.is_empty() {
        return Err(FeatureError::not_found("Change selector is empty"));
    }
    let entries = facts.entries();
    let exact: Vec<&ChangeEntry> = entries
        .iter()
        .filter(|entry| entry.folder == trimmed)
        .collect();
    match exact.as_slice() {
        [] => {}
        [entry] => return Ok(found(entry)),
        _ => {
            return Err(FeatureError::conflict(format!(
                "Change selector \"{trimmed}\" matches folders in more than one location"
            )));
        }
    }
    if trimmed.bytes().all(|byte| byte.is_ascii_digit())
        && let Ok(number) = trimmed.parse::<u128>()
    {
        let matches: Vec<&ChangeEntry> = entries
            .iter()
            .filter(|entry| leading_number(&entry.folder) == Some(number))
            .collect();
        match matches.as_slice() {
            [] => {}
            [entry] => return Ok(found(entry)),
            _ => {
                return Err(FeatureError::conflict(format!(
                    "Change id \"{trimmed}\" matches {} preserved folders",
                    matches.len()
                )));
            }
        }
    }
    Err(FeatureError::not_found(format!(
        "Change \"{trimmed}\" was not found"
    )))
}

/// Builds the found-change view of one listing entry.
fn found(entry: &ChangeEntry) -> Found {
    Found {
        folder: entry.folder.clone(),
        path: entry.path.clone(),
        location: entry.location,
    }
}

/// The leading digit run of a folder name, or `None` without digits.
fn leading_number(folder: &str) -> Option<u128> {
    let digits = leading_digits(folder);
    if digits.is_empty() {
        None
    } else {
        digits.parse().ok()
    }
}

/// The leading ASCII digit run of a folder name.
fn leading_digits(folder: &str) -> &str {
    let end = folder
        .bytes()
        .position(|byte| !byte.is_ascii_digit())
        .unwrap_or(folder.len());
    &folder[..end]
}

/// The folder name without its leading number and one hyphen.
pub(crate) fn slug(folder: &str) -> String {
    let end = leading_digits(folder).len();
    if end == 0 {
        return folder.to_owned();
    }
    let rest = &folder[end..];
    rest.strip_prefix('-').unwrap_or(rest).to_owned()
}

/// The leading number as JavaScript's number, or `None` without digits.
pub(crate) fn numeric_id(folder: &str) -> Option<f64> {
    leading_number(folder)?.to_string().parse::<f64>().ok()
}

/// The proposal's title, or the folder name when it has none.
pub(crate) fn title(change: &Change) -> String {
    if change.title.is_empty() {
        change.folder.clone()
    } else {
        change.title.clone()
    }
}

/// Builds the document object from the model and records.
fn build(
    root: &Path,
    change: &Change,
    land: Option<&LandFacts>,
    now_ms: i64,
    limits: &NoticeLimits,
) -> Value {
    let mut fields = vec![
        ("folderKey", Value::string(change.folder.clone())),
        ("id", optional_number(numeric_id(&change.folder))),
        ("slug", Value::string(slug(&change.folder))),
        ("title", Value::string(title(change))),
        ("state", Value::string(location(change.location))),
        ("location", Value::string(location(change.location))),
        (
            "planner",
            optional_string(read_planner(&change.path).as_deref()),
        ),
        ("brief", optional_string(brief(&change.path).as_deref())),
        ("goal", Value::string(change.goal.clone())),
        ("review", review::value(root, change, limits)),
        ("land", land_value(change, land)),
        ("nextStep", next_value(change.next.as_ref())),
        ("planHandoff", plan_handoff(change)),
        ("autoSteer", Value::Null),
        ("planRun", plan_run(change)),
        ("rejection", rejection(change)),
        ("dependsOn", Value::strings(&change.depends_on)),
        ("reads", Value::strings(&change.reads)),
        ("writes", Value::strings(&change.writes)),
        ("asOf", Value::string(timestamp_text(now_ms))),
        ("tasks", task::array(root, change, now_ms)),
    ];
    if !change.runs_after.is_empty() {
        fields.push(("runsAfter", crate::runs_after::value(&change.runs_after)));
    }
    Value::object(fields)
}

/// The text of `brief.md` below its frontmatter, or `None` without the file.
/// Implements: rust-show/change-document
fn brief(folder: &Path) -> Option<String> {
    let text = fs::read_to_string(folder.join("brief.md")).ok()?;
    Some(markdown_body(&text).to_owned())
}

/// The land object of an archived change, or null for another change.
/// Implements: rust-show/change-document
fn land_value(change: &Change, land: Option<&LandFacts>) -> Value {
    if !change.archived {
        return Value::Null;
    }
    let events = crate::events::read(change);
    let Some(view) = crate::archived::land_view(change, land, &events.timeline) else {
        return Value::Null;
    };
    json::land_value(&view)
}

/// The next step object, or null for a rejected change.
/// Implements: rust-show/change-document
pub(crate) fn next_value(next: Option<&NextStep>) -> Value {
    next.map_or(Value::Null, |next| {
        Value::object(vec![
            ("state", Value::string(next.state())),
            ("command", optional_string(next.command())),
            ("detail", optional_string(next.detail())),
        ])
    })
}

/// The planner handoff text and prompt presence, or null for a rejected change.
/// Implements: rust-show/change-document
fn plan_handoff(change: &Change) -> Value {
    if change.location == Location::Rejected {
        return Value::Null;
    }
    let path = change.path.to_string_lossy();
    let text = format!(
        "You are the planner for osq change {}.\nRead {path}/plan-prompt.md and follow it exactly; it is your complete prompt.\n",
        change.folder
    );
    let prompt_ready = change.path.join("plan-prompt.md").is_file();
    Value::object(vec![
        ("text", Value::string(text)),
        ("promptReady", Value::Bool(prompt_ready)),
    ])
}

/// The planner run record of an active change, or null without one.
/// Implements: rust-show/change-document
fn plan_run(change: &Change) -> Value {
    if change.location != Location::Active {
        return Value::Null;
    }
    let Some(record) = read_plan_run(&change.path, Path::new("/proc")) else {
        return Value::Null;
    };
    let started = (record.outcome == AutoSteerOutcome::Running).then(|| record.at.clone());
    Value::object(vec![
        ("outcome", Value::string(record.outcome.as_str())),
        ("startedAt", optional_string(started.as_deref())),
        ("detail", optional_string(record.detail.as_deref())),
    ])
}

/// The recorded rejection of a rejected change, or null.
/// Implements: rust-show/change-document
fn rejection(change: &Change) -> Value {
    rejection_value(change.location, &change.path)
}

/// The rejection object of a rejected folder, or null.
/// Implements: rust-show/change-document
pub(crate) fn rejection_value(location: Location, path: &Path) -> Value {
    if location != Location::Rejected {
        return Value::Null;
    }
    let Some(rejection) = read_rejection(path) else {
        return Value::Null;
    };
    Value::object(vec![
        ("reason", Value::string(rejection.reason)),
        ("timestamp", Value::string(rejection.timestamp)),
    ])
}
