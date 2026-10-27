//! Helpers shared by the doctor feature's tests.

/// Removes doctor's last line when it is the stray-processes warning.
///
/// The line break before the removed line goes with it, and a final line
/// break the text ends with stays.
///
/// Implements: rust-doctor/doctor-tests-ignore-strays
#[must_use]
pub fn without_strays(text: &str) -> String {
    let kept = text.strip_suffix('\n').unwrap_or(text);
    let start = kept.rfind('\n').map_or(0, |index| index + 1);
    if !kept[start..].starts_with("[warn] stray-processes: ") {
        return text.to_owned();
    }
    let mut result = kept[..start.saturating_sub(1)].to_owned();
    if text.ends_with('\n') && !result.is_empty() {
        result.push('\n');
    }
    result
}
