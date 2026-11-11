//! The installed osq program's build key and the new-build check.

use std::fs;
use std::path::Path;
use std::time::SystemTime;

/// The size and modified time of the installed osq program.
///
/// Implements: rust-watch/build-key
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BuildKey {
    /// The program file's length in bytes.
    pub len: u64,
    /// The program file's modified time.
    pub modified: SystemTime,
}

/// Reads the installed program's build key, or none when it is not a file.
///
/// A program that is missing for a moment while a build replaces it gives
/// none, so it is not a new build yet, and no build is waited on to settle.
///
/// Implements: rust-watch/build-key
#[must_use]
pub fn build_key(program: &Path) -> Option<BuildKey> {
    let metadata = fs::metadata(program).ok()?;
    if !metadata.is_file() {
        return None;
    }
    Some(BuildKey {
        len: metadata.len(),
        modified: metadata.modified().ok()?,
    })
}

/// Whether `now` is a new build over `start`, which needs both keys.
///
/// Implements: rust-watch/build-key
#[must_use]
pub fn build_changed(start: Option<&BuildKey>, now: Option<&BuildKey>) -> bool {
    match (start, now) {
        (Some(start), Some(now)) => start != now,
        _ => false,
    }
}
