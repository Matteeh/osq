//! Writing a record and keeping the records of an ended attempt.

use std::fs;
use std::io;

use osq_core::Envelope;

use super::records::folder_names;
use super::{ChangeState, EventStream, StateRecord};
use crate::write::write_durable;

impl ChangeState {
    /// Replaces `record` with `text`, creating its folder when missing.
    ///
    /// # Errors
    ///
    /// Returns the error of creating the record's folder or of writing the
    /// record durably.
    ///
    /// Implements: rust-storage/record-writes
    pub fn write(&self, record: StateRecord<'_>, text: &str) -> io::Result<()> {
        let path = self.folder().join(record.path());
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        write_durable(&path, text.as_bytes())
    }

    /// Writes `record` and then appends `event` to `stream`.
    ///
    /// When the record cannot be written, no event is appended.
    ///
    /// # Errors
    ///
    /// Returns the error of writing the record or of appending the event.
    ///
    /// Implements: rust-storage/record-writes
    pub fn write_with_event(
        &self,
        record: StateRecord<'_>,
        text: &str,
        stream: EventStream<'_>,
        event: &Envelope,
    ) -> io::Result<()> {
        self.write(record, text)?;
        self.append_event(stream, event)
    }

    /// Forgets everything osq recorded about the change except its manifest and plan log.
    ///
    /// A change without a `.run/` folder stays as it is.
    ///
    /// # Errors
    ///
    /// Returns the error of reading `.run/` or of removing one of its entries.
    ///
    /// Implements: rust-storage/record-writes
    pub fn reset_to_draft(&self) -> io::Result<()> {
        let run = self.folder().join(".run");
        let entries = match fs::read_dir(&run) {
            Ok(entries) => entries,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(error),
        };
        let manifest = self.folder().join(StateRecord::Manifest.path());
        let plan_log = self.folder().join(StateRecord::PlanLog.path());
        for entry in entries {
            let path = entry?.path();
            if path == manifest || path == plan_log {
                continue;
            }
            if path.is_dir() {
                fs::remove_dir_all(&path)?;
            } else {
                fs::remove_file(&path)?;
            }
        }
        Ok(())
    }

    /// Removes `record`. A missing record is an error.
    ///
    /// # Errors
    ///
    /// Returns the error of removing the record.
    ///
    /// Implements: rust-storage/record-writes
    pub fn remove(&self, record: StateRecord<'_>) -> io::Result<()> {
        fs::remove_file(self.folder().join(record.path()))
    }

    /// Gives the highest attempt number a kept file of `record` has.
    ///
    /// Gives zero when there is none.
    ///
    /// Implements: rust-storage/kept-attempts
    #[must_use]
    pub fn last_kept(&self, record: StateRecord<'_>) -> u64 {
        let (_, name, suffix) = record.parts();
        let path = self.folder().join(record.path());
        let Some(folder) = path.parent() else {
            return 0;
        };
        let prefix = format!("{name}.");
        let mut highest = 0;
        for file in folder_names(folder) {
            let Some(rest) = file.strip_prefix(&prefix) else {
                continue;
            };
            let Some(number) = rest.strip_suffix(suffix) else {
                continue;
            };
            if !number.bytes().all(|byte| byte.is_ascii_digit()) {
                continue;
            }
            let Ok(value) = number.parse::<u64>() else {
                continue;
            };
            highest = highest.max(value);
        }
        highest
    }

    /// Keeps each of `records` the change has as `attempt`, then appends `event`.
    ///
    /// Gives the kept files' paths in the change folder.
    ///
    /// # Errors
    ///
    /// Returns the error of renaming a record or of appending the event.
    ///
    /// Implements: rust-storage/kept-attempts
    pub fn keep(
        &self,
        records: &[StateRecord<'_>],
        attempt: u64,
        stream: EventStream<'_>,
        event: &Envelope,
    ) -> io::Result<Vec<String>> {
        let mut kept = Vec::new();
        for &record in records {
            if !self.has(record) {
                continue;
            }
            let target = record.kept_path(attempt);
            fs::rename(
                self.folder().join(record.path()),
                self.folder().join(&target),
            )?;
            kept.push(target);
        }
        self.append_event(stream, event)?;
        Ok(kept)
    }
}
