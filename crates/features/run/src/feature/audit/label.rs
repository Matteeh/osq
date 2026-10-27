//! The pure writer labelling of a stale done task's differing paths.

use std::collections::{BTreeMap, BTreeSet};

use osq_core::scope::scope_covers_path;
use osq_kernel_storage::ScopeHash;

/// One later done task's scope and recorded file hashes.
pub(crate) struct Later<'a> {
    /// The task's number, for the highest-writer rule.
    pub(crate) number: u64,
    /// The task file's scope entries.
    pub(crate) scope: &'a [String],
    /// The done marker's recorded file hashes.
    pub(crate) files: &'a BTreeMap<String, Option<String>>,
}

/// One differing path and the writer that explains it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Attribution {
    /// The decorated path, such as `src/a.txt (modified)`.
    pub(crate) path: String,
    /// The writer's label: a task number, `manual`, `sync` or `unknown`.
    pub(crate) attribution: String,
}

/// The differing paths without their ` (<kind>)` suffix, in order.
pub(crate) fn paths(differing: &[String]) -> Vec<String> {
    differing
        .iter()
        .map(|entry| raw(entry).to_owned())
        .collect()
}

/// Labels each decorated differing path with its first matching writer.
pub(crate) fn attribute(
    differing: &[String],
    later: &[Later<'_>],
    current: &ScopeHash,
    manual: &BTreeSet<String>,
    sync: &BTreeSet<String>,
) -> Vec<Attribution> {
    differing
        .iter()
        .map(|entry| {
            let path = raw(entry);
            let attribution = writer(path, current, later)
                .or_else(|| manual.contains(path).then(|| "manual".to_owned()))
                .or_else(|| sync.contains(path).then(|| "sync".to_owned()))
                .unwrap_or_else(|| "unknown".to_owned());
            Attribution {
                path: entry.clone(),
                attribution,
            }
        })
        .collect()
}

/// One decorated path without its ` (<kind>)` suffix.
fn raw(display: &str) -> &str {
    [" (added)", " (deleted)", " (modified)"]
        .iter()
        .find_map(|suffix| display.strip_suffix(suffix))
        .unwrap_or(display)
}

/// The highest-numbered later done task that carried the path to its hash now.
fn writer(path: &str, current: &ScopeHash, later: &[Later<'_>]) -> Option<String> {
    let now = hash(current, path);
    later
        .iter()
        .filter(|task| scope_covers_path(task.scope, path))
        .filter(|task| task.files.get(path).and_then(Option::as_deref) == now)
        .max_by_key(|task| task.number)
        .map(|task| task.number.to_string())
}

/// The current hash of one path, or none when the path is missing.
fn hash<'a>(current: &'a ScopeHash, path: &str) -> Option<&'a str> {
    current
        .files
        .iter()
        .find(|file| file.path == path)
        .and_then(|file| file.hash.as_deref())
}
