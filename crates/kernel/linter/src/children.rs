//! Scanning test text for child commands that never end on their own.

use crate::scan::ScanError;
use crate::workspace::{
    collect_files, read_text_lossy, relative_slash_path, sort_paths, workspace_members,
};
use std::path::Path;

/// The fifth form, as the rule spells it.
const SET_INTERVAL: &str = "setInterval(() => {})";
/// The fifth form with every whitespace character removed.
const SET_INTERVAL_COMPACT: &str = "setInterval(()=>{}";
/// The sixth form, as the rule spells it.
const FS_MONITOR: &str = "core.fsmonitor sleep";
/// The key the sixth form starts with.
const FS_MONITOR_KEY: &str = "core.fsmonitor";
/// The quoted sleep values the sixth form's hook begins with.
const FS_MONITOR_HOOKS: [&str; 2] = ["\"sleep ", "'sleep "];
/// The forms, in the order the rule lists them.
const FORMS: [&str; 6] = [
    "while :",
    "while true",
    "sleep infinity",
    "tail -f",
    SET_INTERVAL,
    FS_MONITOR,
];

/// One child command in a test file that never ends on its own.
///
/// Implements: rust-linter/unbounded-test-children
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnboundedChild {
    /// The file the text came from, as the caller gave it.
    pub file: String,
    /// The 1-based line the command is on.
    pub line: usize,
    /// The command's form, as the rule writes it.
    pub form: String,
}

/// Returns every child command in `text` that never ends on its own.
///
/// Implements: rust-linter/unbounded-test-children
#[must_use]
pub fn unbounded_children(file: &str, text: &str) -> Vec<UnboundedChild> {
    let mut children = Vec::new();
    for (index, line) in text.lines().enumerate() {
        for form in FORMS {
            if holds_form(line, form) {
                children.push(UnboundedChild {
                    file: file.to_owned(),
                    line: index + 1,
                    form: form.to_owned(),
                });
            }
        }
    }
    children
}

/// Whether `line` holds `form`.
fn holds_form(line: &str, form: &str) -> bool {
    if form == SET_INTERVAL {
        let compact: String = line
            .chars()
            .filter(|character| !character.is_whitespace())
            .collect();
        compact.contains(SET_INTERVAL_COMPACT)
    } else if form == FS_MONITOR {
        line.split_once(FS_MONITOR_KEY)
            .is_some_and(|(_, after)| FS_MONITOR_HOOKS.iter().any(|hook| after.contains(hook)))
    } else {
        line.contains(form)
    }
}

/// Returns every unbounded child in the test files of the workspace at `root`.
///
/// # Errors
///
/// Returns `ScanError::Manifest` for an unusable members array, and
/// `ScanError::Read` for a file it cannot read.
///
/// Implements: rust-linter/workspace-test-children
pub fn workspace_unbounded_children(root: &Path) -> Result<Vec<UnboundedChild>, ScanError> {
    let members = workspace_members(root)?;
    let mut children = Vec::new();
    for member in members {
        let mut files = Vec::new();
        collect_files(&root.join(&member).join("tests"), &mut files, is_test_file);
        sort_paths(&mut files);
        for file in files {
            let text = read_text_lossy(&file)?;
            let name = relative_slash_path(root, &file);
            children.extend(unbounded_children(&name, &text));
        }
    }
    Ok(children)
}

/// Whether a path is a test file the scan reads.
fn is_test_file(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
        return false;
    };
    if !name.contains('.') {
        return true;
    }
    matches!(
        path.extension().and_then(|extension| extension.to_str()),
        Some("rs" | "sh" | "js" | "mjs" | "cjs" | "ts")
    )
}
