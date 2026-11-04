//! Writing the scope a passing task leaves in its done marker.

use std::fmt;
use std::fs;
use std::path::Path;

use yaml_rust2::Yaml;
use yaml_rust2::yaml::Hash;

use super::ScopeHash;
use super::yaml;
use crate::write::write_durable;

/// The resolver version a freshly written marker records.
const SCOPE_RESOLVER: i64 = 2;

/// Why a done marker could not be written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DoneMarkerError {
    /// The display text, naming the marker's path and what failed.
    message: String,
}

impl fmt::Display for DoneMarkerError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for DoneMarkerError {}

/// Writes `.run/done/<task>` with the scope a passing task leaves.
///
/// # Errors
///
/// Returns a `DoneMarkerError` when the marker's folder or file cannot be
/// written.
///
/// Implements: rust-storage/done-marker-write
/// Implements: rust-storage/marker-writes
pub fn write_done_marker(
    folder: &Path,
    task: &str,
    current: &ScopeHash,
    now: &str,
) -> Result<(), DoneMarkerError> {
    let done = folder.join(".run").join("done");
    fs::create_dir_all(&done).map_err(|error| write_error(&done, &error))?;
    let path = done.join(task);
    let mut data = Hash::new();
    data.insert(
        Yaml::String(String::from("scope_resolver")),
        Yaml::Integer(SCOPE_RESOLVER),
    );
    data.insert(
        Yaml::String(String::from("scope_hash")),
        Yaml::String(current.hash.clone()),
    );
    data.insert(Yaml::String(String::from("exit_code")), Yaml::Integer(0));
    data.insert(Yaml::String(String::from("scope_files")), files(current));
    let marker = format!("---\n{}---\n{now}\n", yaml::write(&data));
    write_durable(&path, marker.as_bytes()).map_err(|error| write_error(&path, &error))
}

/// The mapping of each resolved path to its hash or `null`.
///
/// Implements: rust-storage/done-marker-write
fn files(current: &ScopeHash) -> Yaml {
    let mut mapping = Hash::new();
    for file in &current.files {
        let hash = match &file.hash {
            Some(hash) => Yaml::String(hash.clone()),
            None => Yaml::Null,
        };
        mapping.insert(Yaml::String(file.path.clone()), hash);
    }
    Yaml::Hash(mapping)
}

/// The error for a marker that cannot be written.
///
/// Implements: rust-storage/done-marker-write
fn write_error(path: &Path, error: &std::io::Error) -> DoneMarkerError {
    DoneMarkerError {
        message: format!("cannot write {}: {error}", path.display()),
    }
}
