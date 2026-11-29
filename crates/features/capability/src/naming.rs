//! Files outside the specs that name a capability.
//!
//! The generated-move proposal lists every project file that mentions the old
//! capability as a whole word, so a planner knows which files to rewrite. The
//! scan is read-only: it never changes a file it visits.

use std::fs;
use std::path::Path;

/// Directories the scan never descends into.
const OMITTED_DIRS: [&str; 3] = ["node_modules", "dist", "target"];

/// True for a character that glues a name together, as the scan treats it.
fn is_word_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '-'
}

/// True when `text` holds `capability` with no word character beside it.
fn names_capability(text: &str, capability: &str) -> bool {
    for (index, _) in text.match_indices(capability) {
        let before = text[..index].chars().next_back();
        let after = text[index + capability.len()..].chars().next();
        if before.is_none_or(|c| !is_word_char(c)) && after.is_none_or(|c| !is_word_char(c)) {
            return true;
        }
    }
    false
}

/// True when the file at `path` may name `capability`.
fn file_names_capability(path: &Path, capability: &str) -> bool {
    let Ok(bytes) = fs::read(path) else {
        return false;
    };
    if bytes.contains(&0) {
        return false;
    }
    names_capability(&String::from_utf8_lossy(&bytes), capability)
}

/// Walks `dir`, adding the relative paths of the files that name `capability`.
fn walk(root: &Path, dir: &Path, openspec: &Path, capability: &str, found: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        let path = entry.path();
        if kind.is_dir() {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if OMITTED_DIRS.contains(&name.as_ref()) || name.starts_with('.') {
                continue;
            }
            if path == openspec {
                continue;
            }
            walk(root, &path, openspec, capability, found);
        } else if kind.is_file()
            && file_names_capability(&path, capability)
            && let Ok(relative) = path.strip_prefix(root)
        {
            found.push(relative.to_string_lossy().replace('\\', "/"));
        }
    }
}

/// Every project file, relative to the project root and sorted, that holds
/// `capability` with no ASCII letter, digit, `_` or `-` directly before or
/// after it.
///
/// Files holding a NUL byte, the `OpenSpec` root, and directories named
/// `node_modules`, `dist`, `target` or starting with `.` are left out.
///
/// Implements: rust-capability/naming-files
#[must_use]
pub fn find_naming_files(project_root: &Path, capability: &str) -> Vec<String> {
    let openspec = project_root.join("openspec");
    let mut found: Vec<String> = Vec::new();
    walk(
        project_root,
        project_root,
        &openspec,
        capability,
        &mut found,
    );
    found.sort();
    found
}
