//! Comparing a change folder's files with the stamps of an earlier build.
//!
//! A stamp records the location and each file's path, size and modification
//! time. A change whose files are not settled yet or cannot be read gets no
//! stamp, so the build reads it again.
//!
//! Implements: rust-storage/read-model-updates

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use osq_kernel_specs::CapabilityOwnership;
use sha2::{Digest, Sha256};

use crate::read::{ChangeEntry, Location, ManualEdit};

use crate::files;

use super::error::ReadModelError;
use super::labels::TrialLabels;

/// How old a file must be before a build trusts its stamp.
const SETTLED: Duration = Duration::from_secs(2);

/// One file's relative path, size and modification time in a stamp.
struct FileStamp {
    /// The path relative to the change folder, as bytes.
    path: Vec<u8>,
    /// The file's size in bytes.
    size: u64,
    /// The file's modification time.
    modified: SystemTime,
}

/// The stored name of a change's location.
pub(super) fn location_name(location: Location) -> &'static str {
    match location {
        Location::Active => "active",
        Location::Archived => "archived",
        Location::Rejected => "rejected",
    }
}

/// The digest of one change folder's files, or `None` when it is not trusted.
pub(super) fn change_stamp(entry: &ChangeEntry, now: SystemTime) -> Option<String> {
    let mut stamps = Vec::new();
    collect_files(&entry.path, &entry.path, now, &mut stamps)?;
    stamps.sort_by(|left, right| left.path.cmp(&right.path));
    let mut hasher = Sha256::new();
    hash_bytes(&mut hasher, location_name(entry.location).as_bytes());
    hasher.update(
        u64::try_from(stamps.len())
            .unwrap_or(u64::MAX)
            .to_le_bytes(),
    );
    for file in stamps {
        hash_bytes(&mut hasher, &file.path);
        hasher.update(file.size.to_le_bytes());
        hash_time(&mut hasher, file.modified);
    }
    if let Some(stamp) = files::stamp(&entry.path).ok()? {
        hash_bytes(&mut hasher, stamp.as_bytes());
    }
    Some(hex_digest(&hasher.finalize()))
}

/// Collects every file under `dir`, hidden ones included.
fn collect_files(
    root: &Path,
    dir: &Path,
    now: SystemTime,
    files: &mut Vec<FileStamp>,
) -> Option<()> {
    for entry in fs::read_dir(dir).ok()? {
        let entry = entry.ok()?;
        let file_type = entry.file_type().ok()?;
        if file_type.is_dir() {
            collect_files(root, &entry.path(), now, files)?;
            continue;
        }
        let metadata = entry.metadata().ok()?;
        let modified = metadata.modified().ok()?;
        let _settled = now.duration_since(modified).ok()?.checked_sub(SETTLED)?;
        let path = entry.path();
        let relative = path.strip_prefix(root).ok()?;
        files.push(FileStamp {
            path: relative.as_os_str().as_encoded_bytes().to_vec(),
            size: metadata.len(),
            modified,
        });
    }
    Some(())
}

/// The folder names that sit in both the archived and rejected locations.
pub(super) fn duplicated_folders(entries: &[ChangeEntry]) -> BTreeSet<String> {
    let mut archived = BTreeSet::new();
    let mut rejected = BTreeSet::new();
    for entry in entries {
        match entry.location {
            Location::Archived => {
                archived.insert(entry.folder.clone());
            }
            Location::Rejected => {
                rejected.insert(entry.folder.clone());
            }
            Location::Active => {}
        }
    }
    archived.intersection(&rejected).cloned().collect()
}

/// The digest of the labels, manual edits, ownership and osq program.
///
/// # Errors
///
/// Returns [`ReadModelError::Io`] when the osq program's path or metadata
/// cannot be read.
pub(super) fn model_basis(
    labels: &TrialLabels,
    edits: &[ManualEdit],
    ownerships: &[CapabilityOwnership],
) -> Result<String, ReadModelError> {
    let mut hasher = Sha256::new();
    hash_labels(&mut hasher, labels);
    hash_edits(&mut hasher, edits);
    hash_ownerships(&mut hasher, ownerships);
    let program = std::env::current_exe()?;
    let metadata = fs::metadata(&program)?;
    hash_bytes(&mut hasher, program.as_os_str().as_encoded_bytes());
    hasher.update(metadata.len().to_le_bytes());
    hash_time(&mut hasher, metadata.modified()?);
    Ok(hex_digest(&hasher.finalize()))
}

/// Hashes both trial label maps.
fn hash_labels(hasher: &mut Sha256, labels: &TrialLabels) {
    hash_label_map(hasher, &labels.validator);
    hash_label_map(hasher, &labels.traceability);
}

/// Hashes one trial label map in key order.
fn hash_label_map(hasher: &mut Sha256, labels: &std::collections::BTreeMap<String, bool>) {
    hasher.update(
        u64::try_from(labels.len())
            .unwrap_or(u64::MAX)
            .to_le_bytes(),
    );
    for (id, label) in labels {
        hash_bytes(hasher, id.as_bytes());
        hasher.update([u8::from(*label)]);
    }
}

/// Hashes every manual edit record and its lists.
fn hash_edits(hasher: &mut Sha256, edits: &[ManualEdit]) {
    hasher.update(u64::try_from(edits.len()).unwrap_or(u64::MAX).to_le_bytes());
    for edit in edits {
        hash_bytes(hasher, edit.file.as_bytes());
        hash_bytes(hasher, edit.kept_at.as_bytes());
        hash_strings(hasher, &edit.paths);
        hash_strings(hasher, &edit.capabilities);
        hash_bytes(hasher, edit.comment.as_bytes());
    }
}

/// Hashes every capability's ownership globs.
fn hash_ownerships(hasher: &mut Sha256, ownerships: &[CapabilityOwnership]) {
    hasher.update(
        u64::try_from(ownerships.len())
            .unwrap_or(u64::MAX)
            .to_le_bytes(),
    );
    for ownership in ownerships {
        hash_bytes(hasher, ownership.capability.as_bytes());
        hash_strings(hasher, &ownership.globs);
    }
}

/// Hashes a list of strings with its length.
fn hash_strings(hasher: &mut Sha256, values: &[String]) {
    hasher.update(
        u64::try_from(values.len())
            .unwrap_or(u64::MAX)
            .to_le_bytes(),
    );
    for value in values {
        hash_bytes(hasher, value.as_bytes());
    }
}

/// Hashes bytes with their length.
fn hash_bytes(hasher: &mut Sha256, bytes: &[u8]) {
    hasher.update(u64::try_from(bytes.len()).unwrap_or(u64::MAX).to_le_bytes());
    hasher.update(bytes);
}

/// Hashes a system time, keeping times before the epoch distinct.
fn hash_time(hasher: &mut Sha256, time: SystemTime) {
    match time.duration_since(UNIX_EPOCH) {
        Ok(duration) => {
            hasher.update([0]);
            hasher.update(duration.as_nanos().to_le_bytes());
        }
        Err(error) => {
            hasher.update([1]);
            hasher.update(error.duration().as_nanos().to_le_bytes());
        }
    }
}

/// The lowercase hexadecimal form of a digest.
fn hex_digest(bytes: &[u8]) -> String {
    let mut hex = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(hex, "{byte:02x}");
    }
    hex
}
