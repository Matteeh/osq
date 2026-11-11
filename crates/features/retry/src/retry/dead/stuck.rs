//! Marking a task that failed the same way twice as stuck.

use std::fs;
use std::path::Path;

use osq_core::event::StuckData;
use osq_core::{Event, FeatureError};
use osq_kernel_specs::parse_frontmatter;
use osq_kernel_storage::write_durable;
use yaml_rust2::Yaml;
use yaml_rust2::yaml::Hash;

use super::super::{record, text};

/// Marks a task stuck when its active and highest retained fingerprints match.
///
/// Returns whether the task is stuck; an already stuck task is not written.
///
/// # Errors
///
/// Returns a `Failed` error with the command `retry` when the marker or the
/// event cannot be written.
///
/// Implements: rust-retry/stuck-tasks
pub(super) fn mark(change: &Path, task: &str, marker: &str) -> Result<bool, FeatureError> {
    let Some(data) = data(marker) else {
        return Ok(false);
    };
    let Some(fingerprint) = string_field(&data, "fingerprint") else {
        return Ok(false);
    };
    if highest_retained(change, task).as_deref() != Some(fingerprint.as_str()) {
        return Ok(false);
    }
    if bool_field(&data, "stuck") {
        return Ok(true);
    }
    let path = change.join(".run").join("dead").join(format!("{task}.md"));
    let updated = marker.replacen("\n---", "\nstuck: true\n---", 1);
    write_durable(&path, updated.as_bytes())
        .map_err(|error| text::failed(format!("cannot write {}: {error}", path.display())))?;
    record::append_line(
        change,
        task,
        Event::Stuck(StuckData {
            task: task.to_owned(),
            fingerprint,
        }),
    )?;
    Ok(true)
}

/// The marker's parsed frontmatter, or none when it does not parse.
///
/// Implements: rust-retry/stuck-tasks
fn data(marker: &str) -> Option<Hash> {
    parse_frontmatter(marker)
        .ok()
        .map(|frontmatter| frontmatter.data)
}

/// The highest retained marker's fingerprint for `task`, or none.
///
/// The marker is found by number, so `1.10.md` outranks `1.2.md`.
///
/// Implements: rust-retry/stuck-tasks
fn highest_retained(change: &Path, task: &str) -> Option<String> {
    let dir = change.join(".run").join("dead");
    let prefix = format!("{task}.");
    let (_, name) = fs::read_dir(&dir)
        .ok()?
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name();
            let name = name.to_str()?;
            let number = retained_number(name, &prefix)?;
            Some((number, name.to_owned()))
        })
        .max_by_key(|(number, _)| *number)?;
    let marker = fs::read_to_string(dir.join(name)).ok()?;
    data(&marker).and_then(|data| string_field(&data, "fingerprint"))
}

/// The `<n>` of a `<task>.<n>.md` name, or none for any other name.
///
/// Implements: rust-retry/stuck-tasks
fn retained_number(name: &str, prefix: &str) -> Option<u64> {
    name.strip_prefix(prefix)?.strip_suffix(".md")?.parse().ok()
}

/// A non-empty string frontmatter field, or none.
///
/// Implements: rust-retry/stuck-tasks
fn string_field(data: &Hash, key: &str) -> Option<String> {
    data.get(&Yaml::String(key.to_owned()))?
        .as_str()
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

/// Whether a frontmatter field holds the boolean `true`.
///
/// Implements: rust-retry/stuck-tasks
fn bool_field(data: &Hash, key: &str) -> bool {
    matches!(
        data.get(&Yaml::String(key.to_owned())),
        Some(Yaml::Boolean(true))
    )
}
