//! How much review one change's plan needs, and why.

use osq_core::NoticeLimits;
use std::collections::BTreeMap;
use std::path::Path;

use super::facts::{self, Facts};
use super::{Notice, NoticeSeverity, living_capabilities, rules};

/// How much of a person's time a plan asks for before its approval.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReviewLevel {
    /// Small, and nothing stands out.
    Quick,
    /// Something makes it more than a small plan.
    Normal,
    /// It touches what is hard to take back.
    Careful,
}

impl ReviewLevel {
    /// The level's lowercase word in documents.
    ///
    /// Implements: rust-specs/plan-review
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Quick => "quick",
            Self::Normal => "normal",
            Self::Careful => "careful",
        }
    }
}

/// How much review a plan needs and the facts that say so.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanReview {
    /// How much review the plan needs.
    pub level: ReviewLevel,
    /// Why, the heaviest reason first. Never empty.
    pub reasons: Vec<String>,
}

/// Says how much review the plan in one change folder needs.
///
/// `users` holds how many parts use each part, and is none when that cannot be
/// read. A folder without a task that parses has no plan to review.
///
/// Implements: rust-specs/plan-review
#[must_use]
pub fn read_plan_review(
    project_root: &Path,
    folder: &Path,
    limits: &NoticeLimits,
    users: Option<&BTreeMap<String, usize>>,
) -> Option<PlanReview> {
    let facts = facts::read(project_root, folder);
    if facts.tasks.is_empty() {
        return None;
    }
    let notices = rules::items(&facts, &living_capabilities(project_root), limits);
    let mut reasons: Vec<String> = notices
        .iter()
        .filter_map(|notice| notice_reason(notice, &facts))
        .collect();
    reasons.extend(size_reasons(&facts, limits));
    reasons.extend(use_reasons(&facts, limits, users));
    let careful = notices
        .iter()
        .any(|notice| notice.severity == NoticeSeverity::Red);
    let level = match (careful, reasons.is_empty()) {
        (true, _) => ReviewLevel::Careful,
        (false, false) => ReviewLevel::Normal,
        (false, true) => ReviewLevel::Quick,
    };
    if reasons.is_empty() {
        reasons.push(small_reason(&facts));
    }
    Some(PlanReview { level, reasons })
}

/// What a notice says about the plan, or none when it asks for no more review.
fn notice_reason(notice: &Notice, facts: &Facts) -> Option<String> {
    match notice.id {
        "rules_path" => Some("Can change the project's rules".to_owned()),
        "removed_requirement" => {
            let removed = facts
                .deltas
                .iter()
                .map(|change| change.delta.removed.len())
                .sum();
            Some(format!("Removes {}", counted(removed, "requirement")))
        }
        "adr_departure" => Some("Goes against a decision".to_owned()),
        "large_scope" => Some("A task can change many files".to_owned()),
        "package_json" => Some("Can change the packages it uses".to_owned()),
        "new_capability" => Some("Adds a new part".to_owned()),
        _ => None,
    }
}

/// The reasons that come from how big the plan is.
fn size_reasons(facts: &Facts, limits: &NoticeLimits) -> Vec<String> {
    let mut reasons = Vec::new();
    if facts.tasks.len() > limits.quick_tasks {
        reasons.push(format!("Has {} tasks", facts.tasks.len()));
    }
    let written = written(facts);
    if written > limits.quick_requirements {
        reasons.push(format!("Writes {written} requirements"));
    }
    reasons
}

/// The reasons that come from who uses what the plan changes.
fn use_reasons(
    facts: &Facts,
    limits: &NoticeLimits,
    users: Option<&BTreeMap<String, usize>>,
) -> Vec<String> {
    let changed: Vec<&str> = facts
        .deltas
        .iter()
        .filter(|change| {
            let delta = &change.delta;
            !(delta.modified.is_empty() && delta.removed.is_empty() && delta.renamed.is_empty())
        })
        .map(|change| change.name.as_str())
        .collect();
    let Some(users) = users else {
        return vec!["osq could not read which parts use each other".to_owned()];
    };
    changed
        .iter()
        .filter_map(|name| users.get(*name).map(|count| (name, count)))
        .filter(|(_, count)| **count >= limits.wide_uses)
        .map(|(name, count)| format!("Changes {name}, which {count} parts use"))
        .collect()
}

/// Why a plan needs only a quick look.
fn small_reason(facts: &Facts) -> String {
    let tasks = counted(facts.tasks.len(), "task");
    match written(facts) {
        0 => format!("Only {tasks}, and no requirement changes"),
        count => format!("Only {tasks} and {}", counted(count, "requirement")),
    }
}

/// How many requirements the plan adds, changes, removes or renames.
fn written(facts: &Facts) -> usize {
    facts
        .deltas
        .iter()
        .map(|change| {
            let delta = &change.delta;
            [
                delta.added.len(),
                delta.modified.len(),
                delta.removed.len(),
                delta.renamed.len(),
            ]
            .iter()
            .sum::<usize>()
        })
        .sum()
}

/// A count with its noun, `1 task` or `2 tasks`.
fn counted(count: usize, noun: &str) -> String {
    let plural = if count == 1 { "" } else { "s" };
    format!("{count} {noun}{plural}")
}
