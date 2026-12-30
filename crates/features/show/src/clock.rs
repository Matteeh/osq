//! The show feature's clock and the minute times its next step prints.

use std::time::{SystemTime, UNIX_EPOCH};

use osq_kernel_storage::timestamp_text;

/// The current time as epoch milliseconds.
pub(crate) fn now_ms() -> i64 {
    let elapsed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX)
}

/// Writes epoch milliseconds as `YYYY-MM-DD HH:MM UTC`, seconds cut off.
pub(crate) fn minute(ms: i64) -> String {
    let text = timestamp_text(ms);
    format!("{} {} UTC", &text[..10], &text[11..16])
}
