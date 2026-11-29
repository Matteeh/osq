//! Reading a capability split's YAML map.
//!
//! The top level maps each target capability name to an entry with
//! `requirements`, a non-empty list of requirement names of the old
//! capability, and, for a new target, `purpose` and `source`. A new target's
//! entry may carry `group`. Only the checks the map text alone decides live
//! here; the checks against the living `<old>` spec belong to the generator.

use osq_kernel_specs::js_trim;
use yaml_rust2::Yaml;
use yaml_rust2::yaml::Hash;

/// One split target as the map declares it, in map order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoveTarget {
    /// The target capability's name, as the map writes it.
    pub name: String,
    /// The target's group, when the map names a non-blank one.
    pub group: Option<String>,
    /// A new target's purpose, when the map names a non-blank one.
    pub purpose: Option<String>,
    /// A new target's source globs, when the map names at least one.
    pub source: Option<Vec<String>>,
    /// The old capability's requirements the target takes, in map order.
    pub requirements: Vec<String>,
}

/// The refusal for a map that names no target capability.
const NO_CAPABILITY: &str = "the map must name at least one capability";

/// The refusal for a map entry that names no requirement.
const NO_REQUIREMENT: &str = "lists no requirement";

/// The refusal for a requirement the generator writes itself.
const CODE_OWNERSHIP: &str = "Code ownership is generated; leave it out of the map";

/// One YAML key, for looking a field up in a parsed mapping.
fn key(text: &str) -> Yaml {
    Yaml::String(text.to_string())
}

/// A YAML string's text trimmed, or none when it is missing or blank.
pub(crate) fn non_empty_string(value: &Yaml) -> Option<String> {
    let Yaml::String(text) = value else {
        return None;
    };
    let trimmed = js_trim(text);
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

/// Reads a map entry's `requirements`, refusing as TypeScript does.
fn read_requirements(name: &str, value: Option<&Yaml>) -> Result<Vec<String>, String> {
    let Some(Yaml::Array(items)) = value else {
        return Err(format!("map entry {name} {NO_REQUIREMENT}"));
    };
    if items.is_empty() {
        return Err(format!("map entry {name} {NO_REQUIREMENT}"));
    }
    let mut requirements: Vec<String> = Vec::new();
    for item in items {
        let Some(requirement) = non_empty_string(item) else {
            return Err(format!("map entry {name} {NO_REQUIREMENT}"));
        };
        if requirement == "Code ownership" {
            return Err(CODE_OWNERSHIP.to_string());
        }
        if requirements.contains(&requirement) {
            return Err(format!("requirement \"{requirement}\" is mapped twice"));
        }
        requirements.push(requirement);
    }
    Ok(requirements)
}

/// Reads a map entry's `source`, keeping only its non-blank strings.
fn read_source(value: Option<&Yaml>) -> Option<Vec<String>> {
    let Some(Yaml::Array(items)) = value else {
        return None;
    };
    let list: Vec<String> = items.iter().filter_map(non_empty_string).collect();
    if list.is_empty() { None } else { Some(list) }
}

/// Reads the split targets a map text declares, in map order.
///
/// # Errors
///
/// Returns the message TypeScript throws for a map it cannot read.
///
/// Implements: rust-capability/move-map
pub fn read_move_map(text: &str) -> Result<Vec<MoveTarget>, String> {
    let documents =
        yaml_rust2::YamlLoader::load_from_str(text).map_err(|_| NO_CAPABILITY.to_string())?;
    let Some(first) = documents.first() else {
        return Err(NO_CAPABILITY.to_string());
    };
    let Yaml::Hash(record) = first else {
        return Err(NO_CAPABILITY.to_string());
    };
    if record.is_empty() {
        return Err(NO_CAPABILITY.to_string());
    }
    let empty = Hash::new();
    let mut targets: Vec<MoveTarget> = Vec::with_capacity(record.len());
    let mut seen: Vec<String> = Vec::new();
    for (target, value) in record {
        let Yaml::String(name) = target else {
            return Err(NO_CAPABILITY.to_string());
        };
        let entry = match value {
            Yaml::Hash(map) => map,
            _ => &empty,
        };
        let requirements = read_requirements(name, entry.get(&key("requirements")))?;
        for requirement in &requirements {
            if seen.contains(requirement) {
                return Err(format!("requirement \"{requirement}\" is mapped twice"));
            }
            seen.push(requirement.clone());
        }
        targets.push(MoveTarget {
            name: name.clone(),
            group: entry.get(&key("group")).and_then(non_empty_string),
            purpose: entry.get(&key("purpose")).and_then(non_empty_string),
            source: read_source(entry.get(&key("source"))),
            requirements,
        });
    }
    Ok(targets)
}
