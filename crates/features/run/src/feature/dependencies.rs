//! The dependency gate between the scope audit and the verdict.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use osq_core::FeatureError;
use osq_core::event::{DeadReason, DependenciesAddedData, Event};
use osq_kernel_config::Config;
use osq_kernel_specs::scope_files;
use osq_kernel_specs::{Adr, TaskFile, read_decisions};
use osq_kernel_storage::{ChangeEntry, EventStream};
use osq_kernel_vcs::{GitVcs, Vcs};

use crate::feature::{dead, events};

use super::manifests;

/// The decisions folder the denied names are read from.
const DECISIONS: &str = "decisions";

/// The folder the decisions kernel reads capability groups from.
const OPENSPEC: &str = "openspec";

/// The marker body for a task that added packages an accepted ADR denies.
const DENIED_HEADING: &str =
    "---\nreason: denied_dependency\n---\nThe task added packages an accepted ADR denies:\n";

/// The marker body for a task whose manifest dependency tables cannot be read.
const UNREADABLE_HEADING: &str = "---\nreason: denied_dependency\n---\nosq cannot read the dependency tables of these manifests:\n";

/// One package a task added to one manifest.
struct Added {
    /// The manifest's path relative to the tree.
    file: String,
    /// The package name.
    name: String,
}

/// One manifest whose dependency tables cannot be read now.
struct Unreadable {
    /// The manifest's path relative to the tree.
    file: String,
    /// The error the reader gave.
    error: String,
}

/// Records the dependencies a task added and kills it when an ADR denies one.
///
/// # Errors
///
/// Returns a `Failed` error for a `VcsError`, and after recording a
/// `denied_dependency` death when an accepted ADR denies an added package or a
/// manifest cannot be read while an accepted ADR denies some name.
///
/// Implements: rust-run/dependency-gate
/// Implements: rust-run/dead-record
pub(crate) fn check(
    root: &Path,
    entry: &ChangeEntry,
    task: &str,
    task_file: &TaskFile,
    config: &Config,
    death: &dead::Death<'_>,
) -> Result<(), FeatureError> {
    let vcs = GitVcs::new(root).with_timeouts(&config.timeouts);
    let (added, unreadable) = compare(root, &vcs, &manifest_files(root, task_file))?;
    if added.is_empty() && unreadable.is_empty() {
        return Ok(());
    }
    decide(entry, task, &added, &unreadable, death)
}

/// The scoped manifests, as `/`-separated paths in byte order.
fn manifest_files(root: &Path, task_file: &TaskFile) -> Vec<String> {
    scope_files(root, &task_file.scope)
        .into_iter()
        .filter(|path| manifest_name(path).is_some())
        .collect()
}

/// The pairs a task added and the manifests whose current text cannot be read.
///
/// # Errors
///
/// Returns a `Failed` error with the `VcsError`'s display.
fn compare(
    root: &Path,
    vcs: &GitVcs,
    files: &[String],
) -> Result<(Vec<Added>, Vec<Unreadable>), FeatureError> {
    let mut added = Vec::new();
    let mut unreadable = Vec::new();
    for file in files {
        let Some(manifest) = manifest_name(file) else {
            continue;
        };
        let earlier = earlier_names(vcs, file, manifest)?;
        let Some(text) = current_text(root, file) else {
            continue;
        };
        match manifests::names(manifest, &text) {
            Some(Ok(names)) => added.extend(pairs(file, &names, &earlier)),
            Some(Err(error)) => unreadable.push(Unreadable {
                file: file.clone(),
                error,
            }),
            None => {}
        }
    }
    Ok((added, unreadable))
}

/// The pairs of one manifest's current names that its earlier names lack.
fn pairs(file: &str, names: &[String], earlier: &BTreeSet<String>) -> Vec<Added> {
    names
        .iter()
        .filter(|name| !earlier.contains(*name))
        .map(|name| Added {
            file: file.to_owned(),
            name: name.clone(),
        })
        .collect()
}

/// One manifest's text now, or none when it is not a file.
fn current_text(root: &Path, file: &str) -> Option<String> {
    let path = root.join(file);
    if !path.is_file() {
        return None;
    }
    fs::read_to_string(path).ok()
}

/// The decisions, denial lines and death for one non-empty comparison.
fn decide(
    entry: &ChangeEntry,
    task: &str,
    added: &[Added],
    unreadable: &[Unreadable],
    death: &dead::Death<'_>,
) -> Result<(), FeatureError> {
    if !added.is_empty() {
        events::append(
            &entry.path,
            EventStream::Task(task),
            Event::DependenciesAdded(DependenciesAddedData {
                added: added_value(added),
            }),
        )?;
    }
    let root = death.root;
    let records = read_decisions(root, Path::new(DECISIONS), Path::new(OPENSPEC));
    let lines: Vec<String> = added
        .iter()
        .flat_map(|pair| denying_lines(&records.adrs, pair))
        .collect();
    if !lines.is_empty() {
        return denied(entry, task, DENIED_HEADING, &lines, death);
    }
    let denies = records
        .adrs
        .iter()
        .any(|adr| adr.status == "accepted" && !adr.denies.is_empty());
    if unreadable.is_empty() || !denies {
        return Ok(());
    }
    let lines: Vec<String> = unreadable
        .iter()
        .map(|manifest| format!("- {}: {}", manifest.file, manifest.error))
        .collect();
    denied(entry, task, UNREADABLE_HEADING, &lines, death)
}

/// Records a `denied_dependency` death with `lines` after `heading`.
fn denied<T>(
    entry: &ChangeEntry,
    task: &str,
    heading: &str,
    lines: &[String],
    death: &dead::Death<'_>,
) -> Result<T, FeatureError> {
    let marker = marker(heading, lines);
    dead::kill(
        &entry.path,
        &entry.folder,
        task,
        DeadReason::DeniedDependency,
        &marker,
        death,
    )
}

/// One scoped path's manifest file name, or none when it is not a manifest.
fn manifest_name(path: &str) -> Option<&str> {
    match file_name(path) {
        name @ ("package.json" | "Cargo.toml") => Some(name),
        _ => None,
    }
}

/// One scoped path's file name.
fn file_name(path: &str) -> &str {
    Path::new(path)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(path)
}

/// The names `HEAD` declares for one manifest, or none when it has no readable
/// file there.
///
/// # Errors
///
/// Returns a `Failed` error with the `VcsError`'s display.
fn earlier_names(
    vcs: &GitVcs,
    file: &str,
    manifest: &str,
) -> Result<BTreeSet<String>, FeatureError> {
    let text = vcs
        .show("HEAD", file)
        .map_err(|error| FeatureError::failed("run", error.to_string()))?;
    Ok(text
        .and_then(|text| manifests::names(manifest, &text))
        .and_then(Result::ok)
        .map(|names| names.into_iter().collect())
        .unwrap_or_default())
}

/// The `added` value of the `dependencies_added` event.
fn added_value(added: &[Added]) -> serde_json::Value {
    serde_json::Value::Array(
        added
            .iter()
            .map(|pair| {
                serde_json::json!({
                    "file": &pair.file,
                    "name": &pair.name,
                })
            })
            .collect(),
    )
}

/// The denial lines one added pair gets from the accepted ADRs, in ADR order.
fn denying_lines(adrs: &[Adr], pair: &Added) -> Vec<String> {
    adrs.iter()
        .filter(|adr| adr.status == "accepted" && adr.denies.contains(&pair.name))
        .map(|adr| {
            format!(
                "- {} in {}: ADR {}: {}",
                pair.name, pair.file, adr.number, adr.rule
            )
        })
        .collect()
}

/// The full marker for one heading and its lines.
fn marker(heading: &str, lines: &[String]) -> String {
    let mut marker = heading.to_owned();
    for line in lines {
        marker.push_str(line);
        marker.push('\n');
    }
    marker
}
