//! The approval review of one unapproved active change.
//!
//! Implements: rust-show/change-document-review

use std::fs;
use std::path::Path;

use osq_core::NoticeLimits;
use osq_kernel_specs::{
    Delta, PlanReview, Requirement, normalize_requirement_name, parse_frontmatter, read_delta,
    read_living_spec, section,
};
use osq_kernel_storage::Location;

use crate::facts::Facts;
use crate::json::Value;
use crate::model::Change;

use super::value::unsigned;

/// The review object of an active unapproved change, or null for another.
/// Implements: rust-show/change-document-review
pub(super) fn value(root: &Path, change: &Change, facts: &Facts) -> Value {
    if change.location != Location::Active || change.approved_hash.is_some() {
        return Value::Null;
    }
    let Some((digest_text, human_steps)) = crate::digest::review(change) else {
        return Value::Null;
    };
    let proposal = proposal_sections(&change.path);
    Value::object(vec![
        ("goal", Value::string(section_text(&change.goal))),
        ("nonGoals", Value::string(section_text(&change.non_goals))),
        ("surface", Value::string(section_text(&proposal.surface))),
        (
            "decisions",
            Value::string(section_text(&proposal.decisions)),
        ),
        ("humanSteps", Value::string(section_text(&human_steps))),
        ("contract", Value::string(section_text(&change.contract))),
        ("deltas", deltas(root, &change.path)),
        ("digest", crate::json::digest_value(change)),
        ("digestText", Value::string(digest_text)),
        ("notices", notices(change, facts.notice_limits())),
        (
            "need",
            facts
                .plan_review(change)
                .map_or(Value::Null, |review| need(&review)),
        ),
    ])
}

/// How much review a plan needs, as both documents hold it.
///
/// Implements: rust-show/show-plan-review
pub(crate) fn need(review: &PlanReview) -> Value {
    Value::object(vec![
        ("level", Value::string(review.level.as_str())),
        ("reasons", Value::strings(&review.reasons)),
    ])
}

/// The review's notices object for an active unapproved change.
fn notices(change: &Change, limits: &NoticeLimits) -> Value {
    let Some(notices) = crate::digest::notices(change, limits) else {
        return Value::Null;
    };
    let items = notices
        .items
        .iter()
        .map(|notice| {
            Value::object(vec![
                ("id", Value::string(notice.id)),
                ("severity", Value::string(notice.severity.as_str())),
                ("label", Value::string(notice.label.clone())),
                ("detail", Value::string(notice.detail.clone())),
            ])
        })
        .collect();
    Value::object(vec![
        ("notices", Value::Array(items)),
        (
            "maxShown",
            Value::number(unsigned(
                u64::try_from(notices.max_shown).unwrap_or(u64::MAX),
            )),
        ),
        ("unusual", Value::Bool(notices.unusual())),
    ])
}

/// The proposal's surface and decisions sections.
struct ProposalSections {
    /// The trimmed `## Surface` section.
    surface: String,
    /// The trimmed `## Decisions` section.
    decisions: String,
}

/// Reads the surface and decisions sections of a change's proposal or spec.
fn proposal_sections(folder: &Path) -> ProposalSections {
    let path = if folder.join("proposal.md").is_file() {
        folder.join("proposal.md")
    } else {
        folder.join("spec.md")
    };
    let text = fs::read_to_string(path).unwrap_or_default();
    let body = parse_frontmatter(&text)
        .map(|frontmatter| frontmatter.body)
        .unwrap_or(text);
    ProposalSections {
        surface: section(&body, "Surface"),
        decisions: section(&body, "Decisions"),
    }
}

/// A proposal text with HTML comments removed, trimmed.
fn section_text(text: &str) -> String {
    strip_comments(text).trim().to_owned()
}

/// Removes every complete HTML comment from a text.
fn strip_comments(text: &str) -> String {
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

/// One entry per capability folder with a delta spec, in name order.
fn deltas(root: &Path, folder: &Path) -> Value {
    let dir = folder.join("specs");
    let Ok(entries) = fs::read_dir(&dir) else {
        return Value::Array(Vec::new());
    };
    let mut names: Vec<String> = entries
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect();
    names.sort();
    let capabilities = names
        .into_iter()
        .filter_map(|name| {
            let delta = read_delta(&dir.join(&name).join("spec.md")).ok()?;
            let living = living_requirements(root, &name);
            Some(Value::object(vec![
                ("capability", Value::string(name)),
                ("requirements", requirements(&delta, &living)),
            ]))
        })
        .collect();
    Value::Array(capabilities)
}

/// The living requirements of one capability, empty when its spec is absent.
fn living_requirements(root: &Path, capability: &str) -> Vec<Requirement> {
    let path = root
        .join("openspec")
        .join("specs")
        .join(capability)
        .join("spec.md");
    read_living_spec(&path)
        .map(|spec| spec.requirements)
        .unwrap_or_default()
}

/// A delta's requirements in added, modified, removed, renamed order.
fn requirements(delta: &Delta, living: &[Requirement]) -> Value {
    let mut rows = Vec::new();
    for requirement in &delta.added {
        rows.push(entry(
            "added",
            &requirement.name,
            None,
            Some(&requirement.raw),
            Value::Null,
        ));
    }
    for requirement in &delta.modified {
        rows.push(entry(
            "modified",
            &requirement.name,
            None,
            Some(&requirement.raw),
            living_block(living, &requirement.name),
        ));
    }
    for name in &delta.removed {
        rows.push(entry(
            "removed",
            name,
            None,
            None,
            living_block(living, name),
        ));
    }
    for rename in &delta.renamed {
        rows.push(entry(
            "renamed",
            &rename.to,
            Some(&rename.from),
            None,
            living_block(living, &rename.from),
        ));
    }
    Value::Array(rows)
}

/// One delta requirement row.
fn entry(
    operation: &str,
    name: &str,
    from: Option<&str>,
    proposed: Option<&str>,
    living: Value,
) -> Value {
    Value::object(vec![
        ("operation", Value::string(operation)),
        ("name", Value::string(name)),
        ("from", optional(from)),
        ("proposed", optional(proposed)),
        ("living", living),
    ])
}

/// A living requirement's raw block by name, or null when none matches.
fn living_block(living: &[Requirement], name: &str) -> Value {
    let wanted = normalize_requirement_name(name);
    living
        .iter()
        .find(|entry| normalize_requirement_name(&entry.name) == wanted)
        .map_or(Value::Null, |entry| Value::string(entry.raw.clone()))
}

/// A string value, or null.
fn optional(value: Option<&str>) -> Value {
    value.map_or(Value::Null, Value::string)
}
