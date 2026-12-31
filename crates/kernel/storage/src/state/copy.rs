//! Copying records and streams so a command can undo its writes.

use std::fs;

use super::{ChangeState, EventStream, StateRecord};

/// A copy of some of a change's records and event streams.
///
/// Implements: rust-storage/state-copies
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StateCopy {
    /// Each file's path in the change folder and its bytes, or none when missing.
    files: Vec<(String, Option<Vec<u8>>)>,
}

impl ChangeState {
    /// Copies `records` and `streams` as they are, missing ones as missing.
    ///
    /// Implements: rust-storage/state-copies
    #[must_use]
    pub fn copy(&self, records: &[StateRecord<'_>], streams: &[EventStream<'_>]) -> StateCopy {
        let mut files = Vec::new();
        for &record in records {
            let path = record.path();
            files.push((path.clone(), fs::read(self.folder().join(&path)).ok()));
        }
        for &stream in streams {
            let path = format!(".run/events/{}", stream.file_name());
            files.push((path.clone(), fs::read(self.folder().join(&path)).ok()));
        }
        StateCopy { files }
    }

    /// Makes each copied file what it was and removes those that were missing.
    ///
    /// A file that cannot be written is skipped.
    ///
    /// Implements: rust-storage/state-copies
    pub fn put_back(&self, copy: &StateCopy) {
        for (path, bytes) in &copy.files {
            let target = self.folder().join(path);
            match bytes {
                Some(bytes) => {
                    if let Some(folder) = target.parent() {
                        let _ = fs::create_dir_all(folder);
                    }
                    let _ = fs::write(&target, bytes);
                }
                None => {
                    let _ = fs::remove_file(&target);
                }
            }
        }
    }
}
