//! Change selectors and body limits shared by the HTTP write paths.

use axum::http::Uri;

/// The largest body accepted by the writing endpoints, in bytes.
pub(crate) const MAX_BODY_BYTES: usize = 1024 * 1024;
/// The lowest safe selector rule: neither `.` nor `..`.
const DOT: &str = ".";
/// The parent selector that must never reach a command.
const DOT_DOT: &str = "..";

/// Extracts and checks the change selector from the raw request path.
pub(crate) fn selector(uri: &Uri, prefix: &str) -> Option<String> {
    let raw = uri.path().strip_prefix(prefix)?;
    decode_selector(raw)
}

/// Percent-decodes a selector once and refuses every unsafe form.
fn decode_selector(raw: &str) -> Option<String> {
    let mut bytes = Vec::with_capacity(raw.len());
    let mut source = raw.bytes();
    while let Some(byte) = source.next() {
        if byte == b'%' {
            let high = hex_digit(source.next()?)?;
            let low = hex_digit(source.next()?)?;
            bytes.push(high * 16 + low);
        } else {
            bytes.push(byte);
        }
    }
    let decoded = String::from_utf8(bytes).ok()?;
    let unsafe_selector = decoded.is_empty()
        || decoded == DOT
        || decoded == DOT_DOT
        || decoded.starts_with('-')
        || decoded.contains('/')
        || decoded.contains('\\')
        || decoded.contains('\0');
    if unsafe_selector { None } else { Some(decoded) }
}

/// The value of one hex digit byte.
fn hex_digit(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}
