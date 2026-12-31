//! Appending an event line to a change's event stream.

use std::fs;
use std::io;

use osq_core::{Envelope, event_line};

use super::ChangeState;
use crate::write::append_line;

/// One event stream of a change.
///
/// Implements: rust-storage/event-append
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventStream<'a> {
    /// The change's own stream, `change.jsonl`.
    Change,
    /// One task's stream, `<task>.jsonl`.
    Task(&'a str),
    /// The planner's stream, `planner.jsonl`.
    Planner,
}

impl<'a> EventStream<'a> {
    /// Gives `Change` for `change` and a task's stream for any other target.
    ///
    /// Implements: rust-storage/event-append
    #[must_use]
    pub fn of(target: &'a str) -> Self {
        if target == "change" {
            Self::Change
        } else {
            Self::Task(target)
        }
    }

    /// The file name of this stream under `.run/events/`.
    ///
    /// Implements: rust-storage/event-append
    /// Implements: rust-storage/change-event-streams
    pub(super) fn file_name(self) -> String {
        match self {
            Self::Change => String::from("change.jsonl"),
            Self::Task(task) => format!("{task}.jsonl"),
            Self::Planner => String::from("planner.jsonl"),
        }
    }

    /// The stream's path in the change folder `change`.
    ///
    /// Implements: rust-storage/event-append
    #[must_use]
    pub fn path_in(self, change: &str) -> String {
        format!("{change}/.run/events/{}", self.file_name())
    }
}

impl ChangeState {
    /// Appends `event`'s line to `stream`'s file under `.run/events/`.
    ///
    /// # Errors
    ///
    /// Returns the error of creating the events folder or of appending the
    /// line.
    ///
    /// Implements: rust-storage/event-append
    pub fn append_event(&self, stream: EventStream<'_>, event: &Envelope) -> io::Result<()> {
        let folder = self.folder().join(".run").join("events");
        fs::create_dir_all(&folder)?;
        append_line(&folder.join(stream.file_name()), &event_line(event))
    }
}
