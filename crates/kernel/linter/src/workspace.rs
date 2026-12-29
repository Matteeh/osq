//! Scanning a Cargo workspace's runtime code for calls and mutating attributes.

use crate::appends::{AppendCall, append_calls};
use crate::scan::{NodeSpawn, ScanError, node_spawns};
use crate::server_layers::{ForeignName, server_layer_names};
use crate::skips::{MutantSkip, mutant_skips};
use crate::state_names::{StateName, state_names};
use std::fs;
use std::path::{Path, PathBuf};

/// The root manifest's file name.
const MANIFEST: &str = "Cargo.toml";
/// The `[workspace]` table header.
const WORKSPACE_TABLE: &str = "[workspace]";
/// The key naming the workspace's members.
const MEMBERS_KEY: &str = "members";
/// The storage kernel's source folder, whose files may append and name state.
const STORAGE_SRC: &str = "crates/kernel/storage/src/";

/// Returns every Node spawn in the runtime code of the workspace at `root`.
///
/// # Errors
///
/// Returns `ScanError::Manifest` for an unusable members array, and
/// `ScanError::Read` or `ScanError::Parse` for a file it cannot scan.
///
/// Implements: rust-linter/workspace-node-spawns
pub fn workspace_node_spawns(root: &Path) -> Result<Vec<NodeSpawn>, ScanError> {
    scan_workspace(root, node_spawns)
}

/// Returns every mutant skip in the runtime code of the workspace at `root`.
///
/// # Errors
///
/// Returns `ScanError::Manifest` for an unusable members array, and
/// `ScanError::Read` or `ScanError::Parse` for a file it cannot scan.
///
/// Implements: rust-linter/workspace-mutant-skips
pub fn workspace_mutant_skips(root: &Path) -> Result<Vec<MutantSkip>, ScanError> {
    scan_workspace(root, mutant_skips)
}

/// Returns every append call in the workspace at `root` outside the storage kernel.
///
/// # Errors
///
/// Returns `ScanError::Manifest` for an unusable members array, and
/// `ScanError::Read` or `ScanError::Parse` for a file it cannot scan.
///
/// Implements: rust-linter/workspace-append-calls
pub fn workspace_append_calls(root: &Path) -> Result<Vec<AppendCall>, ScanError> {
    let calls = scan_workspace(root, append_calls)?;
    Ok(calls
        .into_iter()
        .filter(|call| !call.file.starts_with(STORAGE_SRC))
        .collect())
}

/// Returns every state name in the workspace at `root` outside the storage kernel.
///
/// # Errors
///
/// Returns `ScanError::Manifest` for an unusable members array, and
/// `ScanError::Read` or `ScanError::Parse` for a file it cannot scan.
///
/// Implements: rust-linter/workspace-state-names
pub fn workspace_state_names(root: &Path) -> Result<Vec<StateName>, ScanError> {
    let names = scan_workspace(root, state_names)?;
    Ok(names
        .into_iter()
        .filter(|name| !name.file.starts_with(STORAGE_SRC))
        .collect())
}

/// Returns every name a server file's layer may not use, in file order.
///
/// # Errors
///
/// Returns `ScanError::Manifest` for an unusable members array, and
/// `ScanError::Read` or `ScanError::Parse` for a file it cannot scan.
///
/// Implements: rust-linter/workspace-server-layers
pub fn workspace_server_layers(root: &Path) -> Result<Vec<ForeignName>, ScanError> {
    scan_workspace(root, server_layer_names)
}

/// Returns what `scan` finds in every member's `src/` folder, in file order.
fn scan_workspace<T, F>(root: &Path, scan: F) -> Result<Vec<T>, ScanError>
where
    F: Fn(&str, &str) -> Result<Vec<T>, ScanError>,
{
    let members = workspace_members(root)?;
    let mut items = Vec::new();
    for member in members {
        let mut files = Vec::new();
        collect_rust_files(&root.join(&member).join("src"), &mut files);
        sort_paths(&mut files);
        for file in files {
            let source = read_text(&file)?;
            let name = relative_slash_path(root, &file);
            items.extend(scan(&name, &source)?);
        }
    }
    Ok(items)
}

/// Returns the member paths of the workspace at `root`, in manifest order.
pub(crate) fn workspace_members(root: &Path) -> Result<Vec<String>, ScanError> {
    let manifest_path = root.join(MANIFEST);
    let manifest = read_text(&manifest_path)?;
    parse_members(&manifest).map_err(|message| ScanError::Manifest {
        path: manifest_path,
        message,
    })
}

/// Reads one file as UTF-8 text, naming its path when it cannot.
pub(crate) fn read_text(path: &Path) -> Result<String, ScanError> {
    fs::read_to_string(path).map_err(|error| ScanError::Read {
        path: path.to_path_buf(),
        message: error.to_string(),
    })
}

/// Reads one file as UTF-8 text with invalid bytes replaced, naming its path when it cannot.
pub(crate) fn read_text_lossy(path: &Path) -> Result<String, ScanError> {
    fs::read(path)
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
        .map_err(|error| ScanError::Read {
            path: path.to_path_buf(),
            message: error.to_string(),
        })
}

/// Sorts paths by the bytes of their OS strings.
pub(crate) fn sort_paths(paths: &mut [PathBuf]) {
    paths.sort_by(|left, right| {
        left.as_os_str()
            .as_encoded_bytes()
            .cmp(right.as_os_str().as_encoded_bytes())
    });
}

/// Collects every file under a directory that `keep` accepts, at any depth.
pub(crate) fn collect_files(dir: &Path, out: &mut Vec<PathBuf>, keep: fn(&Path) -> bool) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_files(&path, out, keep);
        } else if keep(&path) {
            out.push(path);
        }
    }
}

/// Whether a path is a Rust source file.
fn is_rust_file(path: &Path) -> bool {
    path.extension().is_some_and(|extension| extension == "rs")
}

/// Collects every `.rs` file under a directory, at any depth.
pub(crate) fn collect_rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    collect_files(dir, out, is_rust_file);
}

/// Writes a path relative to `root` with `/` separators.
pub(crate) fn relative_slash_path(root: &Path, path: &Path) -> String {
    let relative = path.strip_prefix(root).unwrap_or(path);
    let mut parts = Vec::new();
    for component in relative.components() {
        parts.push(component.as_os_str().to_string_lossy().into_owned());
    }
    parts.join("/")
}

/// Reads the double-quoted members of the `[workspace]` table.
pub(crate) fn parse_members(manifest: &str) -> Result<Vec<String>, String> {
    let lines: Vec<&str> = manifest.lines().collect();
    let start = lines
        .iter()
        .position(|line| strip_comment(line).trim() == WORKSPACE_TABLE)
        .ok_or_else(|| "the manifest has no [workspace] table".to_owned())?;
    let mut collected = String::new();
    let mut collecting = false;
    let mut depth = 0isize;
    for line in &lines[start + 1..] {
        let code = strip_comment(line);
        if collecting {
            collected.push('\n');
            collected.push_str(code);
            depth += bracket_delta(code);
            if depth == 0 {
                break;
            }
        } else {
            let trimmed = code.trim();
            if trimmed.starts_with('[') {
                break;
            }
            let Some(rest) = members_value(trimmed) else {
                continue;
            };
            collecting = true;
            collected.push_str(rest);
            depth = bracket_delta(rest);
            if depth == 0 && rest.contains('[') {
                break;
            }
        }
    }
    if !collecting {
        return Err("the [workspace] table has no members array".to_owned());
    }
    let members = quoted_strings(&collected);
    if let Some(member) = members.iter().find(|member| member.contains('*')) {
        return Err(format!("the workspace member `{member}` holds a wildcard"));
    }
    Ok(members)
}

/// Returns the text after a `members =` key on a line, if the line holds one.
fn members_value(line: &str) -> Option<&str> {
    let rest = line.strip_prefix(MEMBERS_KEY)?;
    let rest = rest.trim_start();
    let rest = rest.strip_prefix('=')?;
    Some(rest.trim_start())
}

/// Returns a line without its `#` comment.
fn strip_comment(line: &str) -> &str {
    match line.find('#') {
        Some(index) => &line[..index],
        None => line,
    }
}

/// Counts array brackets.
fn bracket_delta(text: &str) -> isize {
    let mut depth = 0isize;
    for character in text.chars() {
        match character {
            '[' => depth += 1,
            ']' => depth -= 1,
            _ => {}
        }
    }
    depth
}

/// Reads the double-quoted strings of an array.
fn quoted_strings(text: &str) -> Vec<String> {
    let mut members = Vec::new();
    for (index, part) in text.split('"').enumerate() {
        if index % 2 == 1 {
            members.push(part.to_owned());
        }
    }
    members
}
