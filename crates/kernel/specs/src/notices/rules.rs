//! The nine notice rules and their fixed order.

use crate::js_trim;
use crate::markdown::section;
use crate::markdown::text::is_js_whitespace;
use crate::scope_covers_path;
use osq_core::NoticeLimits;

use super::capability::creates_capability;
use super::departures::adr_departures;
use super::facts::{Facts, is_frozen_test};
use super::{Notice, NoticeSeverity};

/// Every notice one change gives, in rule order.
pub(super) fn items(facts: &Facts, living: &[String], limits: &NoticeLimits) -> Vec<Notice> {
    let mut items = red(facts, limits);
    items.extend(amber(facts, limits));
    items.extend(grey(facts, living));
    items
}

/// The red rules, in order.
fn red(facts: &Facts, limits: &NoticeLimits) -> Vec<Notice> {
    [
        rules_path_notice(facts, limits),
        removed_requirement_notice(facts),
        adr_departure_notice(facts),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// The amber rules, in order.
fn amber(facts: &Facts, limits: &NoticeLimits) -> Vec<Notice> {
    [
        many_tasks_notice(facts, limits),
        large_scope_notice(facts, limits),
        package_json_notice(facts),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// The grey rules, in order.
fn grey(facts: &Facts, living: &[String]) -> Vec<Notice> {
    [
        assumptions_notice(facts),
        tests_modify_notice(facts),
        new_capability_notice(facts, living),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// Builds one notice.
fn notice(
    id: &'static str,
    severity: NoticeSeverity,
    label: impl Into<String>,
    detail: impl Into<String>,
) -> Notice {
    Notice {
        id,
        severity,
        label: label.into(),
        detail: detail.into(),
    }
}

/// A task's resolved scope reaching a project rule file.
fn rules_path_notice(facts: &Facts, limits: &NoticeLimits) -> Option<Notice> {
    let mut patterns: Vec<String> = [
        "AGENTS.md",
        "PLANNER.md",
        "CLAUDE.md",
        "decisions/",
        "templates/",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    patterns.extend(limits.rule_paths.iter().cloned());
    let mut parts = Vec::new();
    for task in &facts.tasks {
        let mut hits: Vec<&str> = task
            .paths
            .iter()
            .map(String::as_str)
            .filter(|path| scope_covers_path(&patterns, path))
            .collect();
        hits.sort_unstable();
        if !hits.is_empty() {
            parts.push(format!("task {}: {}", task.number, hits.join(", ")));
        }
    }
    if parts.is_empty() {
        return None;
    }
    Some(notice(
        "rules_path",
        NoticeSeverity::Red,
        "scope reaches osq's rules",
        parts.join("; "),
    ))
}

/// A delta that removes requirements.
fn removed_requirement_notice(facts: &Facts) -> Option<Notice> {
    let mut parts = Vec::new();
    for change in &facts.deltas {
        for name in &change.delta.removed {
            parts.push(format!("{}: {name}", change.name));
        }
    }
    if parts.is_empty() {
        return None;
    }
    Some(notice(
        "removed_requirement",
        NoticeSeverity::Red,
        "removes requirements",
        parts.join("; "),
    ))
}

/// A departure line in the proposal's decisions.
fn adr_departure_notice(facts: &Facts) -> Option<Notice> {
    let proposal = facts.proposal.as_ref()?;
    let decisions = section(&proposal.body, "Decisions");
    let departures = adr_departures(&decisions);
    if departures.is_empty() {
        return None;
    }
    let detail = departures
        .iter()
        .map(|departure| departure.text.as_str())
        .collect::<Vec<_>>()
        .join("; ");
    Some(notice(
        "adr_departure",
        NoticeSeverity::Red,
        "departs from an ADR",
        detail,
    ))
}

/// More tasks than `max_tasks`.
fn many_tasks_notice(facts: &Facts, limits: &NoticeLimits) -> Option<Notice> {
    let count = facts.tasks.len();
    if count <= limits.max_tasks {
        return None;
    }
    Some(notice(
        "many_tasks",
        NoticeSeverity::Amber,
        format!("{count} tasks"),
        format!("more than notices.maxTasks ({})", limits.max_tasks),
    ))
}

/// A task whose resolved scope holds too many existing files.
fn large_scope_notice(facts: &Facts, limits: &NoticeLimits) -> Option<Notice> {
    let parts: Vec<String> = facts
        .tasks
        .iter()
        .filter(|task| task.existing.len() > limits.max_resolved_files)
        .map(|task| format!("task {}: {} files", task.number, task.existing.len()))
        .collect();
    if parts.is_empty() {
        return None;
    }
    Some(notice(
        "large_scope",
        NoticeSeverity::Amber,
        "large task scope",
        parts.join("; "),
    ))
}

/// A task whose resolved scope holds a `package.json`.
fn package_json_notice(facts: &Facts) -> Option<Notice> {
    let mut parts = Vec::new();
    for task in &facts.tasks {
        let mut hits: Vec<&str> = task
            .paths
            .iter()
            .map(String::as_str)
            .filter(|path| path.rsplit('/').next() == Some("package.json"))
            .collect();
        hits.sort_unstable();
        if !hits.is_empty() {
            parts.push(format!("task {}: {}", task.number, hits.join(", ")));
        }
    }
    if parts.is_empty() {
        return None;
    }
    Some(notice(
        "package_json",
        NoticeSeverity::Amber,
        "package.json in scope",
        parts.join("; "),
    ))
}

/// The proposal's assumptions, unless blank or `None`.
fn assumptions_notice(facts: &Facts) -> Option<Notice> {
    let proposal = facts.proposal.as_ref()?;
    let text = section(&proposal.body, "Assumptions");
    let remaining = strip_html_comments(&text);
    let mut lines: Vec<String> = remaining
        .split('\n')
        .map(js_trim)
        .filter(|line| !line.is_empty())
        .map(|line| strip_list_marker(line).to_owned())
        .collect();
    if lines.len() == 1 && lines[0] == "None" {
        lines.clear();
    }
    if lines.is_empty() {
        return None;
    }
    let label = if lines.len() == 1 {
        "1 assumption".to_owned()
    } else {
        format!("{} assumptions", lines.len())
    };
    Some(notice(
        "assumptions",
        NoticeSeverity::Grey,
        label,
        lines.join("; "),
    ))
}

/// Removes every complete HTML comment from a text.
fn strip_html_comments(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find("<!--") {
        let Some(end) = rest[start.saturating_add(4)..].find("-->") else {
            break;
        };
        out.push_str(&rest[..start]);
        rest = &rest[start
            .saturating_add(4)
            .saturating_add(end)
            .saturating_add(3)..];
    }
    out.push_str(rest);
    out
}

/// A line without one leading `-` list marker and its whitespace.
fn strip_list_marker(line: &str) -> &str {
    let Some(rest) = line.strip_prefix('-') else {
        return line;
    };
    if rest.chars().next().is_some_and(is_js_whitespace) {
        rest.trim_start_matches(is_js_whitespace)
    } else {
        line
    }
}

/// A task that may change preexisting tests.
fn tests_modify_notice(facts: &Facts) -> Option<Notice> {
    let mut parts = Vec::new();
    for task in &facts.tasks {
        if !task.tests_modify {
            continue;
        }
        let mut tests: Vec<&str> = task
            .existing
            .iter()
            .map(String::as_str)
            .filter(|path| is_frozen_test(path))
            .collect();
        tests.sort_unstable();
        if tests.is_empty() {
            parts.push(format!("task {}", task.number));
        } else {
            parts.push(format!("task {}: {}", task.number, tests.join(", ")));
        }
    }
    if parts.is_empty() {
        return None;
    }
    Some(notice(
        "tests_modify",
        NoticeSeverity::Grey,
        "tests.modify",
        parts.join("; "),
    ))
}

/// A delta that creates a capability.
fn new_capability_notice(facts: &Facts, living: &[String]) -> Option<Notice> {
    let declared: &[String] = facts
        .proposal
        .as_ref()
        .map_or(&[], |proposal| proposal.declared.as_slice());
    let mut names = Vec::new();
    for change in &facts.deltas {
        if creates_capability(&change.name, &change.delta, declared, living) {
            names.push(change.name.clone());
        }
    }
    if names.is_empty() {
        return None;
    }
    Some(notice(
        "new_capability",
        NoticeSeverity::Grey,
        "new capability",
        names.join("; "),
    ))
}
