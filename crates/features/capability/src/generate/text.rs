//! The delta text a generated capability move writes.
//!
//! Every moved requirement is carried verbatim, so the ADDED block is byte for
//! byte the REMOVED one. The builders here turn a [`MovePlan`] into the old
//! capability's REMOVED delta, each target's ADDED delta, and the list of files
//! to write in order.
//!
//! Implements: rust-capability/capability-move

use super::plan::{CODE_OWNERSHIP, MovePlan, PlannedTarget};

/// One written file: its path relative to the change folder and its bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PlannedWrite {
    /// The path relative to the change folder.
    pub(crate) rel: String,
    /// The file's bytes.
    pub(crate) content: String,
}

/// Each glob in backticks, joined as `a`, `a and b`, and `a, b, and c`.
fn ownership_list(globs: &[String]) -> String {
    let quoted: Vec<String> = globs.iter().map(|glob| format!("`{glob}`")).collect();
    let (last, front) = quoted
        .split_last()
        .expect("an ownership block has at least one glob");
    match front {
        [] => last.clone(),
        [only] => format!("{only} and {last}"),
        _ => format!("{}, and {last}", front.join(", ")),
    }
}

/// The generated Code ownership requirement.
fn ownership_block(target: &str, globs: &[String]) -> String {
    let list = ownership_list(globs);
    format!(
        "### Requirement: Code ownership\n<!-- source: {} -->\nThe {target} capability SHALL own {list}.\n\n#### Scenario: Codebase ownership boundaries\n- **WHEN** file ownership is resolved for {target}\n- **THEN** system maps {list} to {target}",
        globs.join(", ")
    )
}

/// One removed requirement block.
fn removed_block(name: &str, target: &str, kind: &str) -> String {
    format!(
        "### Requirement: {name}\n**Reason**: Moved to {target} by a generated capability {kind}.\n**Migration**: {target} carries the same requirement, byte for byte."
    )
}

/// The `specs/<old>/spec.md` delta text.
fn removed_delta_text(old: &str, plan: &MovePlan) -> String {
    let mut blocks: Vec<String> = plan
        .removed
        .iter()
        .map(|(name, target)| removed_block(name, target, plan.kind))
        .collect();
    if plan.emptied && plan.has_code_ownership {
        blocks.push(format!(
            "### Requirement: {CODE_OWNERSHIP}\n**Reason**: {old} has no requirement left after this generated {}.\n**Migration**: Each capability that takes its requirements declares its own Code ownership.",
            plan.kind
        ));
    }
    format!(
        "# Spec Delta: {old}\n\n## REMOVED Requirements\n\n{}\n",
        blocks.join("\n\n")
    )
}

/// The `specs/<target>/spec.md` delta text.
fn target_delta_text(target: &PlannedTarget) -> String {
    let mut blocks: Vec<String> = target
        .requirements
        .iter()
        .map(|requirement| requirement.raw.clone())
        .collect();
    if !target.living && !target.globs.is_empty() {
        blocks.push(ownership_block(&target.name, &target.globs));
    }
    let mut lines: Vec<String> = vec![format!("# Spec Delta: {}", target.name), String::new()];
    if !target.living {
        lines.push("## Purpose".to_string());
        lines.push(String::new());
        lines.push(target.purpose.clone());
        lines.push(String::new());
    }
    lines.push("## ADDED Requirements".to_string());
    lines.push(String::new());
    lines.push(blocks.join("\n\n"));
    format!("{}\n", lines.join("\n"))
}

/// The files a plan writes, in write order, relative to the change folder.
///
/// Implements: rust-capability/capability-move
pub(crate) fn planned_writes(old: &str, plan: &MovePlan) -> Vec<PlannedWrite> {
    let mut writes = vec![PlannedWrite {
        rel: format!("specs/{old}/spec.md"),
        content: removed_delta_text(old, plan),
    }];
    for target in &plan.targets {
        if let (false, Some(sidecar)) = (target.living, &target.sidecar) {
            writes.push(PlannedWrite {
                rel: format!("specs/{}/osq.yml", target.name),
                content: sidecar.clone(),
            });
        }
        writes.push(PlannedWrite {
            rel: format!("specs/{}/spec.md", target.name),
            content: target_delta_text(target),
        });
    }
    writes
}
