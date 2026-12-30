//! Capability pages: one page per living capability.
//!
//! Implements: rust-docs/capability-pages

use std::path::Path;

use osq_core::Graph;
use osq_kernel_specs::{
    Adr, AppliesTo, DecisionRecords, LivingSpec, Requirement, living_capabilities,
    read_living_spec, read_sidecar,
};
use serde::Serialize;

use super::code_map::{self, CodeMapEntry};
use super::recent::{self, ArchivedChange, RecentChange};
use super::text;

/// One living capability read for its page.
pub(super) struct LivingCapability {
    /// The capability's folder name.
    pub(super) name: String,
    /// The group its sidecar names, or none.
    group: Option<String>,
    /// The parsed living spec.
    spec: LivingSpec,
}

/// One capability page in the docs document.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct CapabilityPage {
    /// The capability's name.
    pub(super) name: String,
    /// The capability's group, or null.
    pub(super) group: Option<String>,
    /// The purpose of its living spec.
    purpose: String,
    /// The requirements of its living spec.
    requirements: Vec<RequirementPage>,
    /// The accepted decisions that govern it.
    decisions: Vec<DecisionSummary>,
    /// The patterns its Code ownership names.
    ownership: Vec<String>,
    /// The code map, null when no tag names the capability.
    code_map: Option<Vec<CodeMapEntry>>,
    /// The last archived changes that touched it.
    recent_changes: Vec<RecentChange>,
}

/// One requirement of a capability page.
#[derive(Debug, Serialize)]
struct RequirementPage {
    /// The requirement's name.
    name: String,
    /// The names of its scenarios.
    scenarios: Vec<String>,
    /// Its SHALL sentence, else its first sentence.
    shall: String,
}

/// One accepted decision that governs a capability.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct DecisionSummary {
    /// The decision's number.
    number: String,
    /// The decision's title.
    title: String,
    /// The decision's rule.
    rule: String,
    /// Whether the decision applies to every capability.
    applies_to_all: bool,
}

/// Reads every living capability with its name, group and spec.
///
/// Implements: rust-docs/capability-pages
pub(super) fn living(root: &Path) -> Vec<LivingCapability> {
    let specs = root.join("openspec").join("specs");
    let mut entries = Vec::new();
    for name in living_capabilities(root) {
        let folder = specs.join(&name);
        let Ok(spec) = read_living_spec(&folder.join("spec.md")) else {
            continue;
        };
        let group = read_sidecar(&folder.join("osq.yml"))
            .ok()
            .map(|sidecar| sidecar.group);
        entries.push(LivingCapability { name, group, spec });
    }
    entries
}

/// Builds one page for each living capability, in name order.
///
/// Implements: rust-docs/capability-pages
pub(super) fn pages(
    living: &[LivingCapability],
    records: &DecisionRecords,
    archived: &[ArchivedChange],
    graph: Option<&Graph>,
) -> Vec<CapabilityPage> {
    living
        .iter()
        .map(|entry| page(entry, records, archived, graph))
        .collect()
}

/// Builds one capability's page.
fn page(
    entry: &LivingCapability,
    records: &DecisionRecords,
    archived: &[ArchivedChange],
    graph: Option<&Graph>,
) -> CapabilityPage {
    let requirements = entry
        .spec
        .requirements
        .iter()
        .map(requirement_page)
        .collect();
    let decisions = records
        .adrs
        .iter()
        .filter(|adr| adr.status == "accepted" && governs(adr, &entry.name))
        .map(decision_summary)
        .collect();
    CapabilityPage {
        name: entry.name.clone(),
        group: entry.group.clone(),
        purpose: entry.spec.purpose.clone(),
        requirements,
        decisions,
        ownership: entry.spec.code_ownership.clone(),
        code_map: code_map::for_capability(graph, &entry.name, &entry.spec.requirements),
        recent_changes: recent::for_capability(archived, &entry.name),
    }
}

/// Builds one requirement page.
fn requirement_page(requirement: &Requirement) -> RequirementPage {
    RequirementPage {
        name: requirement.name.clone(),
        scenarios: requirement
            .scenarios
            .iter()
            .map(|scenario| scenario.name.clone())
            .collect(),
        shall: text::shall_sentence(&requirement.body),
    }
}

/// Builds one governing decision summary.
fn decision_summary(adr: &Adr) -> DecisionSummary {
    DecisionSummary {
        number: adr.number.clone(),
        title: adr.title.clone(),
        rule: adr.rule.clone(),
        applies_to_all: matches!(adr.applies_to.as_ref(), Some(AppliesTo::All)),
    }
}

/// Whether a decision governs a capability.
fn governs(adr: &Adr, capability: &str) -> bool {
    match &adr.governs {
        AppliesTo::All => true,
        AppliesTo::Capabilities(names) => names.iter().any(|name| name == capability),
    }
}
