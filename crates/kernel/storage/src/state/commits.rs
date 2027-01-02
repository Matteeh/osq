//! Knowing which records' commits were made, when git does not hold them.

use std::io;

use super::records::folder_names;
use super::{ChangeState, StateRecord};
use crate::files;

/// The folder of the notes, under `.run/`.
pub(super) const FOLDER: &str = "committed";

impl ChangeState {
    /// Notes that the commit that belongs to `record` was made.
    ///
    /// # Errors
    ///
    /// Returns the error of writing the note.
    ///
    /// Implements: rust-storage/commit-notes
    pub fn note_commit(&self, record: StateRecord<'_>) -> io::Result<()> {
        files::write(&self.note_of(record), b"")
    }

    /// Gives the done and dead tasks whose commit was not made since the
    /// record was last written, in task order.
    ///
    /// Implements: rust-storage/commit-notes
    #[must_use]
    pub fn uncommitted_tasks(&self) -> Vec<StateTask> {
        let run = self.folder().join(".run");
        let done = folder_names(&run.join("done"))
            .into_iter()
            .map(StateTask::Done);
        let dead = folder_names(&run.join("dead"))
            .into_iter()
            .filter_map(|name| Some(StateTask::Dead(name.strip_suffix(".md")?.to_owned())));
        let mut tasks: Vec<StateTask> = done
            .chain(dead)
            .filter(|task| task.number().is_some() && !self.is_noted(task.record()))
            .collect();
        tasks.sort_by_key(StateTask::number);
        tasks
    }

    /// Whether the note of `record` is as new as the record.
    fn is_noted(&self, record: StateRecord<'_>) -> bool {
        files::modified(&self.note_of(record)).is_ok_and(|noted| {
            self.written_at(record)
                .is_none_or(|written| noted >= written)
        })
    }

    /// Where the note of `record` is.
    fn note_of(&self, record: StateRecord<'_>) -> std::path::PathBuf {
        let (folder, name, suffix) = record.parts();
        self.folder()
            .join(".run")
            .join(FOLDER)
            .join(folder)
            .join(format!("{name}{suffix}"))
    }
}

/// A task that ended.
///
/// Implements: rust-storage/commit-notes
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StateTask {
    /// The task is done.
    Done(String),
    /// The task died.
    Dead(String),
}

impl StateTask {
    /// Gives the record that says how the task ended.
    ///
    /// Implements: rust-storage/commit-notes
    #[must_use]
    pub fn record(&self) -> StateRecord<'_> {
        match self {
            Self::Done(task) => StateRecord::Done(task),
            Self::Dead(task) => StateRecord::Dead(task),
        }
    }

    /// The task's number, or `None` for a kept attempt or the whole change.
    fn number(&self) -> Option<u64> {
        let (Self::Done(task) | Self::Dead(task)) = self;
        task.parse().ok()
    }
}
