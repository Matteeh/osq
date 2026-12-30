//! The docs document: the site the docs operation answers with.
//!
//! Implements: rust-docs/docs-document

mod capability;
mod code_map;
mod decision;
mod recent;
mod text;

use std::collections::BTreeMap;
use std::path::Path;

use osq_kernel_linter::build_link_graph;
use osq_kernel_specs::read_decisions;
use serde::Serialize;

use capability::CapabilityPage;
use decision::AdrPage;

/// The project-relative folder of the decisions.
const DECISIONS: &str = "decisions";
/// The project-relative folder of the living specs and changes.
const OPENSPEC: &str = "openspec";

/// One group of capability names in the docs document.
#[derive(Debug, Serialize)]
struct DocsGroup {
    /// The group's name.
    name: String,
    /// Its capability names, in capability order.
    capabilities: Vec<String>,
}

/// The whole docs document.
#[derive(Debug, Serialize)]
struct DocsSite {
    /// The document's version, always 1.
    version: u32,
    /// The groups of capabilities, by name and last `ungrouped`.
    groups: Vec<DocsGroup>,
    /// One page per living capability, by name.
    capabilities: Vec<CapabilityPage>,
    /// One page per decision, by number.
    adrs: Vec<AdrPage>,
}

/// Builds the docs document for `root` as JSON.
///
/// # Errors
///
/// Returns a `serde_json` error when the document cannot be serialized.
///
/// Implements: rust-docs/docs-document
pub(crate) fn document(root: &Path) -> Result<serde_json::Value, serde_json::Error> {
    serde_json::to_value(site(root))
}

/// Builds the docs site for `root`.
fn site(root: &Path) -> DocsSite {
    let living = capability::living(root);
    let records = read_decisions(root, Path::new(DECISIONS), Path::new(OPENSPEC));
    let archived = recent::archived(root);
    let graph = build_link_graph(root, Path::new(DECISIONS), Path::new(OPENSPEC)).ok();
    let capabilities = capability::pages(&living, &records, &archived, graph.as_ref());
    let living_names: Vec<String> = living.iter().map(|entry| entry.name.clone()).collect();
    let adrs = decision::pages(root, &living_names, &records);
    let groups = build_groups(&capabilities);
    DocsSite {
        version: 1,
        groups,
        capabilities,
        adrs,
    }
}

/// Groups capability pages by group name, `ungrouped` last when any.
fn build_groups(capabilities: &[CapabilityPage]) -> Vec<DocsGroup> {
    let mut named: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut ungrouped = Vec::new();
    for page in capabilities {
        match &page.group {
            Some(group) => named
                .entry(group.clone())
                .or_default()
                .push(page.name.clone()),
            None => ungrouped.push(page.name.clone()),
        }
    }
    let mut groups: Vec<DocsGroup> = named
        .into_iter()
        .map(|(name, capabilities)| DocsGroup { name, capabilities })
        .collect();
    if !ungrouped.is_empty() {
        groups.push(DocsGroup {
            name: "ungrouped".to_owned(),
            capabilities: ungrouped,
        });
    }
    groups
}
