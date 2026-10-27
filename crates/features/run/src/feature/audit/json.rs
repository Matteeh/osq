//! The JSON text the audit writes into its marker and event lines.

use std::fmt::Write as _;
use std::time::Duration;

use super::label::Attribution;

/// One text as a JSON string.
pub(crate) fn string(value: &str) -> String {
    let mut text = String::from("\"");
    for character in value.chars() {
        match character {
            '"' => text.push_str("\\\""),
            '\\' => text.push_str("\\\\"),
            '\n' => text.push_str("\\n"),
            '\r' => text.push_str("\\r"),
            '\t' => text.push_str("\\t"),
            other if other <= '\u{1f}' => {
                let _ = write!(text, "\\u{:04x}", other as u32);
            }
            other => text.push(other),
        }
    }
    text.push('"');
    text
}

/// A list of texts as a JSON string array.
pub(crate) fn strings(values: &[String]) -> String {
    let items: Vec<String> = values.iter().map(|value| string(value)).collect();
    format!("[{}]", items.join(","))
}

/// One attribution list as a JSON object array.
pub(crate) fn attribution(values: &[Attribution]) -> String {
    let items: Vec<String> = values
        .iter()
        .map(|item| {
            format!(
                "{{\"path\":{},\"attribution\":{}}}",
                string(&item.path),
                string(&item.attribution)
            )
        })
        .collect();
    format!("[{}]", items.join(","))
}

/// One duration as TypeScript rounds it to two decimal places in seconds.
pub(crate) fn duration(duration: Duration) -> String {
    let rounded = (duration.as_secs_f64() * 100.0).round() / 100.0;
    let text = format!("{rounded:.2}");
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}
