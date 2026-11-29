//! The plan a generated capability move is made of.
//!
//! The generator validates a move and turns it into a [`MovePlan`] here: the
//! requirement blocks each target receives, the removed blocks the old
//! capability loses, and each new target's sidecar and group.
//!
//! Implements: rust-capability/capability-move

use osq_kernel_specs::{Requirement, parse_sidecar};

use crate::map::MoveTarget;

/// The requirement the generator writes itself.
pub(crate) const CODE_OWNERSHIP: &str = "Code ownership";

/// The group a capability without one is given.
pub(crate) const UNGROUPED: &str = "ungrouped";

/// One target's share of a move, ready to write.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PlannedTarget {
    /// The target capability's name.
    pub(crate) name: String,
    /// Whether the target already has a living spec.
    pub(crate) living: bool,
    /// A new target's purpose.
    pub(crate) purpose: String,
    /// A new target's Code ownership globs.
    pub(crate) globs: Vec<String>,
    /// The group a new target's sidecar names.
    pub(crate) group: Option<String>,
    /// A new target's sidecar text, or none for a living target.
    pub(crate) sidecar: Option<String>,
    /// The blocks the target receives, in living order.
    pub(crate) requirements: Vec<Requirement>,
}

/// A validated rename or split.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MovePlan {
    /// The move's kind, `rename` or `split`.
    pub(crate) kind: &'static str,
    /// The targets, in map or rename order.
    pub(crate) targets: Vec<PlannedTarget>,
    /// The removed requirement names with the target that takes each.
    pub(crate) removed: Vec<(String, String)>,
    /// Whether no requirement other than Code ownership stays in the old spec.
    pub(crate) emptied: bool,
    /// Whether the old spec has a Code ownership requirement.
    pub(crate) has_code_ownership: bool,
}

/// The globs of a requirement block's `<!-- source: ... -->` comment.
fn source_globs(raw: &str) -> Vec<String> {
    for (start, _) in raw.match_indices("<!--") {
        let after = &raw[start + 4..];
        let trimmed = after.trim_start();
        if starts_ascii_ignore_case(trimmed.as_bytes(), b"source:") {
            let body = trimmed["source:".len()..].trim_start();
            let Some(end) = find_ascii_ignore_case(body.as_bytes(), b"-->") else {
                return Vec::new();
            };
            return body[..end]
                .split(',')
                .map(str::trim)
                .filter(|entry| !entry.is_empty())
                .map(str::to_string)
                .collect();
        }
    }
    Vec::new()
}

/// The first index of `needle` in `haystack`, ignoring ASCII case.
fn find_ascii_ignore_case(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window.eq_ignore_ascii_case(needle))
}

/// True when `haystack` starts with `needle`, ignoring ASCII case.
fn starts_ascii_ignore_case(haystack: &[u8], needle: &[u8]) -> bool {
    haystack
        .get(..needle.len())
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case(needle))
}

/// The sidecar text of a new target's group.
pub(crate) fn format_sidecar(group: &str) -> String {
    format!("group: {group}\n")
}

/// Reads a sidecar's group, or none when it is missing or has a problem.
fn sidecar_group(raw: Option<&str>) -> Option<String> {
    let text = raw?;
    parse_sidecar(text).ok().map(|sidecar| sidecar.group)
}

/// Builds the plan for a rename that empties the old capability.
///
/// Implements: rust-capability/capability-move
pub(crate) fn rename_plan(
    spec: &osq_kernel_specs::LivingSpec,
    to: &str,
    sidecar_raw: Option<&str>,
) -> MovePlan {
    let code = spec
        .requirements
        .iter()
        .find(|requirement| requirement.name == CODE_OWNERSHIP);
    let moved: Vec<Requirement> = spec
        .requirements
        .iter()
        .filter(|requirement| requirement.name != CODE_OWNERSHIP)
        .cloned()
        .collect();
    let group = sidecar_group(sidecar_raw).unwrap_or_else(|| UNGROUPED.to_string());
    let sidecar = sidecar_raw.map_or_else(|| format_sidecar(UNGROUPED), str::to_string);
    MovePlan {
        kind: "rename",
        targets: vec![PlannedTarget {
            name: to.to_string(),
            living: false,
            purpose: spec.purpose.clone(),
            globs: code.map_or_else(Vec::new, |requirement| source_globs(&requirement.raw)),
            group: Some(group),
            sidecar: Some(sidecar),
            requirements: moved.clone(),
        }],
        removed: moved
            .iter()
            .map(|requirement| (requirement.name.clone(), to.to_string()))
            .collect(),
        emptied: true,
        has_code_ownership: code.is_some(),
    }
}

/// Refuses a split whose targets the living `<old>` spec cannot satisfy.
///
/// Implements: rust-capability/capability-move
pub(crate) fn validate_split(
    from: &str,
    spec: &osq_kernel_specs::LivingSpec,
    targets: &[MoveTarget],
    living: &[String],
) -> Result<(), String> {
    for target in targets {
        if target.name == from {
            return Err(format!("the map cannot name {from}"));
        }
        if living.contains(&target.name) {
            if target.purpose.is_some() || target.group.is_some() || target.source.is_some() {
                return Err(format!(
                    "map entry {} already has a living spec; leave out purpose, group and source",
                    target.name
                ));
            }
        } else if target.purpose.is_none() || target.source.is_none() {
            return Err(format!(
                "map entry {} needs purpose and source",
                target.name
            ));
        }
        for requirement in &target.requirements {
            if !spec
                .requirements
                .iter()
                .any(|block| &block.name == requirement)
            {
                return Err(format!("{from} has no requirement \"{requirement}\""));
            }
        }
    }
    Ok(())
}

/// Builds the plan for a split.
///
/// Implements: rust-capability/capability-move
pub(crate) fn split_plan(
    spec: &osq_kernel_specs::LivingSpec,
    targets: &[MoveTarget],
    living: &[String],
    old_group: Option<&str>,
) -> MovePlan {
    let code = spec
        .requirements
        .iter()
        .find(|requirement| requirement.name == CODE_OWNERSHIP);
    let owner: Vec<(String, String)> = targets
        .iter()
        .flat_map(|target| {
            target
                .requirements
                .iter()
                .map(|requirement| (requirement.clone(), target.name.clone()))
        })
        .collect();
    let owner_of = |name: &str| {
        owner
            .iter()
            .find(|(requirement, _)| requirement == name)
            .map(|(_, target)| target.clone())
    };
    let moved: Vec<Requirement> = spec
        .requirements
        .iter()
        .filter(|requirement| {
            requirement.name != CODE_OWNERSHIP && owner_of(&requirement.name).is_some()
        })
        .cloned()
        .collect();
    let remaining = spec.requirements.iter().filter(|requirement| {
        requirement.name != CODE_OWNERSHIP && owner_of(&requirement.name).is_none()
    });
    let planned: Vec<PlannedTarget> = targets
        .iter()
        .map(|target| {
            let requirements: Vec<Requirement> = moved
                .iter()
                .filter(|requirement| owner_of(&requirement.name).as_deref() == Some(&target.name))
                .cloned()
                .collect();
            if living.contains(&target.name) {
                return PlannedTarget {
                    name: target.name.clone(),
                    living: true,
                    purpose: String::new(),
                    globs: Vec::new(),
                    group: None,
                    sidecar: None,
                    requirements,
                };
            }
            let group = target
                .group
                .clone()
                .or_else(|| old_group.map(str::to_string))
                .unwrap_or_else(|| UNGROUPED.to_string());
            PlannedTarget {
                name: target.name.clone(),
                living: false,
                purpose: target.purpose.clone().unwrap_or_default(),
                globs: target.source.clone().unwrap_or_default(),
                group: Some(group.clone()),
                sidecar: Some(format_sidecar(&group)),
                requirements,
            }
        })
        .collect();
    MovePlan {
        kind: "split",
        targets: planned,
        removed: moved
            .iter()
            .map(|requirement| {
                (
                    requirement.name.clone(),
                    owner_of(&requirement.name).unwrap_or_default(),
                )
            })
            .collect(),
        emptied: remaining.count() == 0,
        has_code_ownership: code.is_some(),
    }
}
