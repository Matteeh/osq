//! Code maps: for each scenario, the items implementing its requirement and
//! the test files covering it.
//!
//! Implements: rust-docs/code-map

use std::collections::BTreeSet;

use osq_core::{EdgeKind, Graph, NodeId, tag_id};
use osq_kernel_specs::Requirement;
use serde::Serialize;

/// One scenario's code map entry.
#[derive(Debug, Serialize)]
pub(super) struct CodeMapEntry {
    /// The name of the entry's requirement.
    requirement: String,
    /// The name of the entry's scenario.
    scenario: String,
    /// The items implementing the requirement, by file and line.
    functions: Vec<CodeMapFunction>,
    /// The test files covering the scenario, by name.
    tests: Vec<String>,
}

/// One item in a code map entry.
#[derive(Clone, Debug, Serialize)]
pub(super) struct CodeMapFunction {
    /// The file relative to the project root.
    file: String,
    /// The 1-based line of the item's name.
    line: usize,
    /// The item's name.
    name: String,
}

/// Builds a capability's code map, or none when no tag names it.
///
/// Implements: rust-docs/code-map
pub(super) fn for_capability(
    graph: Option<&Graph>,
    capability: &str,
    requirements: &[Requirement],
) -> Option<Vec<CodeMapEntry>> {
    let graph = graph?;
    let mut entries = Vec::new();
    let mut tagged = false;
    for requirement in requirements {
        let requirement_id = requirement_id(capability, &requirement.name);
        tagged |= has_tag(graph, &requirement_id, EdgeKind::Implements);
        let functions = functions_for(graph, &requirement_id);
        for scenario in &requirement.scenarios {
            let scenario_id = scenario_id(capability, &scenario.name);
            tagged |= has_tag(graph, &scenario_id, EdgeKind::Covers);
            entries.push(CodeMapEntry {
                requirement: requirement.name.clone(),
                scenario: scenario.name.clone(),
                functions: functions.clone(),
                tests: tests_for(graph, &scenario_id),
            });
        }
    }
    if tagged { Some(entries) } else { None }
}

/// The requirement id of a capability and requirement name.
fn requirement_id(capability: &str, name: &str) -> NodeId {
    NodeId::Requirement(format!("{capability}/{}", tag_id(name)))
}

/// The scenario id of a capability and scenario name.
fn scenario_id(capability: &str, name: &str) -> NodeId {
    NodeId::Scenario(format!("{capability}/{}", tag_id(name)))
}

/// Whether any edge of `kind` ends at `id`.
fn has_tag(graph: &Graph, id: &NodeId, kind: EdgeKind) -> bool {
    graph.edges_of(kind).any(|edge| edge.to == *id)
}

/// The items whose `Implements:` edge ends at `requirement`, by file and line.
fn functions_for(graph: &Graph, requirement: &NodeId) -> Vec<CodeMapFunction> {
    let mut found = BTreeSet::new();
    for edge in graph.edges_of(EdgeKind::Implements) {
        if edge.to != *requirement {
            continue;
        }
        let Some(node) = graph.node(&edge.from) else {
            continue;
        };
        let Some(location) = &node.location else {
            continue;
        };
        let Some(line) = location.line else {
            continue;
        };
        found.insert((location.file.clone(), line, node.name.clone()));
    }
    found
        .into_iter()
        .map(|(file, line, name)| CodeMapFunction { file, line, name })
        .collect()
}

/// The test files whose `Covers:` edge ends at `scenario`, by name.
fn tests_for(graph: &Graph, scenario: &NodeId) -> Vec<String> {
    let mut found = BTreeSet::new();
    for edge in graph.edges_of(EdgeKind::Covers) {
        if edge.to != *scenario || !matches!(edge.from, NodeId::Test(_)) {
            continue;
        }
        let Some(node) = graph.node(&edge.from) else {
            continue;
        };
        let Some(location) = &node.location else {
            continue;
        };
        found.insert(location.file.clone());
    }
    found.into_iter().collect()
}
