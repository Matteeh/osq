//! Writing the rejection record and its event with TypeScript's bytes.

use std::io;
use std::path::Path;

use osq_core::event::{Envelope, Event, RejectedData};
use osq_kernel_storage::{ChangeState, EventStream, StateRecord};

/// Writes the rejection record and appends the `rejected` event line.
///
/// Implements: rust-approve/rejection-record
/// Implements: rust-storage/record-writes
pub(crate) fn write(folder: &Path, reason: &str, timestamp: &str) -> io::Result<()> {
    let reason_json = json_string(reason)?;
    let timestamp_json = json_string(timestamp)?;
    let marker = format!("---\nreason: {reason_json}\ntimestamp: {timestamp_json}\n---\n");
    let envelope = Envelope {
        timestamp: timestamp.to_owned(),
        event: Event::Rejected(RejectedData {
            reason: reason.to_owned(),
        }),
    };
    ChangeState::at(folder).write_with_event(
        StateRecord::Rejection,
        &marker,
        EventStream::Change,
        &envelope,
    )
}

/// One value as a JSON string, as TypeScript's `JSON.stringify` writes it.
fn json_string(value: &str) -> io::Result<String> {
    serde_json::to_string(value).map_err(io::Error::other)
}
