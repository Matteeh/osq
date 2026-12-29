//! Writing a marker together with the event that belongs to it.

use std::io;

use osq_core::Envelope;

use super::{ChangeState, EventStream};
use crate::read::{PlanRunRecord, write_plan_run};

/// A marker a caller writes together with its event.
///
/// Implements: rust-storage/marker-with-event
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Marker<'a> {
    /// The change's `.run/plan-run.md` record.
    PlanRun(&'a PlanRunRecord),
}

impl ChangeState {
    /// Writes `marker` and then appends the event that belongs to it.
    ///
    /// When the marker cannot be written the error is returned and nothing is
    /// appended.
    ///
    /// # Errors
    ///
    /// Returns the error of writing the marker or of appending the event.
    ///
    /// Implements: rust-storage/marker-with-event
    pub fn write_marker(
        &self,
        marker: Marker<'_>,
        stream: EventStream<'_>,
        event: &Envelope,
    ) -> io::Result<()> {
        match marker {
            Marker::PlanRun(record) => write_plan_run(self.folder(), record)?,
        }
        self.append_event(stream, event)
    }
}
