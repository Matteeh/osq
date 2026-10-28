//! The refusal and IO texts a change lock gives, apart from its IO.

use std::fmt;
use std::time::Duration;

use super::{ChangeLockError, HolderKind};

impl fmt::Display for ChangeLockError {
    /// Writes the refusal or IO text of rust-loop "Change lock refusal".
    ///
    /// Implements: rust-loop/change-lock-refusal
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Busy {
                change,
                holder,
                age,
            } => match holder {
                Some(holder) => write!(
                    formatter,
                    "{change} is busy: a {} (pid {}) has held its lock for {}; {}",
                    holder.kind,
                    holder.pid,
                    age_text(age.unwrap_or_default()),
                    advice(holder.kind, change),
                ),
                None => write!(
                    formatter,
                    "{change} is busy: another process holds its lock; try again in a moment"
                ),
            },
            Self::Io { change, message } => {
                write!(
                    formatter,
                    "change lock of {change} could not be taken: {message}"
                )
            }
        }
    }
}

/// What a refused command should do about a holder of this kind.
///
/// Implements: rust-loop/change-lock-refusal
fn advice(kind: HolderKind, change: &str) -> String {
    match kind {
        HolderKind::Task | HolderKind::Verify => {
            format!("wait for it to end, or run osq show {change} to follow it")
        }
        HolderKind::Command => "try again when it ends".to_owned(),
    }
}

/// Writes an age as seconds, minutes and seconds, or hours and minutes.
///
/// Implements: rust-loop/change-lock-refusal
pub(crate) fn age_text(age: Duration) -> String {
    let seconds = age.as_secs();
    if seconds < 60 {
        format!("{seconds}s")
    } else if seconds < 3600 {
        format!("{}m {}s", seconds / 60, seconds % 60)
    } else {
        format!("{}h {}m", seconds / 3600, (seconds % 3600) / 60)
    }
}
