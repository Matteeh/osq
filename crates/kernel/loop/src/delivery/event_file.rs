//! Reading the complete new lines of one event file.

/// The bytes up to and including the last newline, or nothing without one.
///
/// Implements: rust-loop/event-delivery
pub(crate) fn complete(bytes: &[u8]) -> &[u8] {
    match bytes.iter().rposition(|byte| *byte == b'\n') {
        Some(end) => &bytes[..=end],
        None => &[],
    }
}

/// The complete lines of `complete`, without their newlines.
///
/// `complete` always ends in a newline, so a final empty line is not one.
///
/// Implements: rust-loop/event-delivery
pub(crate) fn lines(bytes: &[u8]) -> Vec<&[u8]> {
    if bytes.is_empty() {
        return Vec::new();
    }
    bytes[..bytes.len() - 1]
        .split(|byte| *byte == b'\n')
        .collect()
}
