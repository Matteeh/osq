//! Reading and writing autopilot's change marker and stop record.
//!
//! The marker's `.run/autopilot.md` and the stop's
//! `openspec/.run/autopilot-stop.md` keep TypeScript's bytes, so either osq
//! reads the other's files.
//!
//! Implements: rust-storage/autopilot-marker-record
//! Implements: rust-storage/autopilot-stop-writer

use std::fmt::Write as _;
use std::fs;
use std::io;
use std::path::Path;

use osq_kernel_specs::parse_frontmatter;
use yaml_rust2::Yaml;
use yaml_rust2::yaml::Hash;

use super::AutopilotStop;
use super::queue_approval::yaml_string;
use crate::write::write_durable;

/// One change folder's `.run/autopilot.md` record.
///
/// Implements: rust-storage/autopilot-marker-record
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AutopilotMarker {
    /// The queue item's slug.
    pub item: String,
    /// The queue approval's hash autopilot ran under.
    pub queue_approval: String,
    /// ISO time the change was created.
    pub created_at: String,
    /// ISO time autopilot started the planner.
    pub planner_started_at: Option<String>,
    /// ISO time autopilot approved the plan.
    pub approved_at: Option<String>,
}

/// Reads a change folder's `.run/autopilot.md`, or `None` for a missing or
/// unusable file.
///
/// Implements: rust-storage/autopilot-marker-record
#[must_use]
pub fn read_autopilot_marker(folder: &Path) -> Option<AutopilotMarker> {
    let content = fs::read_to_string(folder.join(".run").join("autopilot.md")).ok()?;
    let frontmatter = parse_frontmatter(&content).ok()?;
    let data = &frontmatter.data;
    Some(AutopilotMarker {
        item: string_field(data, "item")?,
        queue_approval: string_field(data, "queue_approval")?,
        created_at: string_field(data, "created_at")?,
        planner_started_at: optional_string(data, "planner_started_at"),
        approved_at: optional_string(data, "approved_at"),
    })
}

/// Writes a change folder's `.run/autopilot.md` with TypeScript's bytes.
///
/// # Errors
///
/// Returns the error of creating `.run/` or of the durable write.
///
/// Implements: rust-storage/autopilot-marker-record
pub fn write_autopilot_marker(folder: &Path, marker: &AutopilotMarker) -> io::Result<()> {
    let run = folder.join(".run");
    fs::create_dir_all(&run)?;
    let text = marker_text(marker);
    write_durable(&run.join("autopilot.md"), text.as_bytes())
}

/// Writes `<project_root>/openspec/.run/autopilot-stop.md` with TypeScript's
/// bytes.
///
/// # Errors
///
/// Returns the error of creating `openspec/.run/` or of the durable write.
///
/// Implements: rust-storage/autopilot-stop-writer
pub fn write_autopilot_stop(project_root: &Path, stop: &AutopilotStop) -> io::Result<()> {
    let folder = project_root.join("openspec").join(".run");
    fs::create_dir_all(&folder)?;
    let text = stop_text(stop);
    write_durable(&folder.join("autopilot-stop.md"), text.as_bytes())
}

/// Removes `<project_root>/openspec/.run/autopilot-stop.md`.
///
/// A missing file is no error.
///
/// # Errors
///
/// Returns any error other than the stop not being there.
///
/// Implements: rust-storage/autopilot-stop-removal
pub fn remove_autopilot_stop(project_root: &Path) -> io::Result<()> {
    let path = project_root
        .join("openspec")
        .join(".run")
        .join("autopilot-stop.md");
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

/// The exact bytes of a marker TypeScript writes.
fn marker_text(marker: &AutopilotMarker) -> String {
    let mut text = String::from("---\n");
    let _ = writeln!(text, "item: {}", yaml_string(&marker.item));
    let _ = writeln!(
        text,
        "queue_approval: {}",
        yaml_string(&marker.queue_approval)
    );
    let _ = writeln!(text, "created_at: {}", yaml_string(&marker.created_at));
    if let Some(value) = &marker.planner_started_at {
        let _ = writeln!(text, "planner_started_at: {}", yaml_string(value));
    }
    if let Some(value) = &marker.approved_at {
        let _ = writeln!(text, "approved_at: {}", yaml_string(value));
    }
    text.push_str("---\n");
    text
}

/// The exact bytes of a stop TypeScript writes.
fn stop_text(stop: &AutopilotStop) -> String {
    let mut text = String::from("---\n");
    let _ = writeln!(text, "reason: {}", yaml_string(&stop.reason));
    let _ = writeln!(text, "item: {}", yaml_string(&stop.item));
    if let Some(change) = &stop.change {
        let _ = writeln!(text, "change: {}", yaml_string(change));
    }
    let _ = writeln!(text, "command: {}", yaml_string(&stop.command));
    let _ = writeln!(text, "at: {}", yaml_string(&stop.at));
    text.push_str("---\n");
    if let Some(detail) = &stop.detail
        && !detail.is_empty()
    {
        text.push_str(detail);
        if !detail.ends_with('\n') {
            text.push('\n');
        }
    }
    text
}

/// A top-level frontmatter key's string value, or `None` without one.
fn string_field(data: &Hash, key: &str) -> Option<String> {
    data.get(&Yaml::String(key.to_owned()))?
        .as_str()
        .map(ToOwned::to_owned)
}

/// A top-level frontmatter key's string value when it is a string, else
/// `None`.
fn optional_string(data: &Hash, key: &str) -> Option<String> {
    data.get(&Yaml::String(key.to_owned()))
        .and_then(Yaml::as_str)
        .map(ToOwned::to_owned)
}
