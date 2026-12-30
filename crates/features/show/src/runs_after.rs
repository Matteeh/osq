//! The `Runs after:` line and `runsAfter` member of a show.

use osq_kernel_vcs::Awaited;

use crate::json::Value;

/// The `Runs after: <entries>` line, or none when the list is empty.
///
/// Implements: rust-show/show-runs-after
pub(crate) fn line(entries: &[Awaited]) -> Option<String> {
    if entries.is_empty() {
        return None;
    }
    let rendered: Vec<String> = entries.iter().map(entry_line).collect();
    Some(format!("Runs after: {}", rendered.join(", ")))
}

/// One entry as the text line prints it.
/// Implements: rust-show/show-runs-after
fn entry_line(entry: &Awaited) -> String {
    let Some(capabilities) = &entry.overlap else {
        return format!("{} (depends_on)", entry.folder);
    };
    let suffix = if entry.reapproved {
        "; approved again since"
    } else {
        ""
    };
    format!(
        "{} (also writes {}{suffix})",
        entry.folder,
        capabilities.join(", ")
    )
}

/// The `runsAfter` array value of the JSON and change documents.
///
/// Implements: rust-show/show-runs-after
pub(crate) fn value(entries: &[Awaited]) -> Value {
    Value::Array(entries.iter().map(entry_value).collect())
}

/// One `runsAfter` object, its keys in TypeScript's order.
/// Implements: rust-show/show-runs-after
fn entry_value(entry: &Awaited) -> Value {
    let capabilities = match &entry.overlap {
        Some(capabilities) => Value::strings(capabilities),
        None => Value::Null,
    };
    let mut fields = vec![
        ("folder", Value::string(entry.folder.clone())),
        ("capabilities", capabilities),
    ];
    if entry.reapproved {
        fields.push(("reapproved", Value::Bool(true)));
    }
    Value::object(fields)
}
