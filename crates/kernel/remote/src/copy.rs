//! Working copies of plans a server keeps for a planner on another machine.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use osq_core::{Printed, parse_change_id};
use osq_kernel_storage::{PlanFileError, read_plan_files, replace_plan_files};

use crate::RemoteError;
use crate::client::Client;
use crate::server::Server;

/// The marker before the change folder in a plan handoff line.
const HANDOFF_MARKER: &str = ": ask your planning tool to plan change ";
/// The marker between the change folder and the next step in a handoff line.
const HANDOFF_NEXT: &str = " \u{2014} next: ";
/// The start of the handoff's last line about Claude Code.
const CLAUDE_LINE: &str = "\nIn Claude Code,";

/// The folder and next marker of one server plan handoff line.
struct Handoff {
    /// The server folder path before the marker.
    server_path: String,
    /// The change folder name after the marker.
    folder: String,
}

/// Sends every working copy that one argument of a `lint` names.
pub(crate) fn upload_copies(
    client: &Client<'_>,
    server: &Server,
    home: &Path,
    args: &[String],
) -> Result<(), RemoteError> {
    let root = work_root(server, home);
    let copies = working_copies(&root)?;
    for arg in args {
        let Ok(id) = parse_change_id(arg, false) else {
            continue;
        };
        let Some(folder) = copies.iter().find(|name| id.names(name)) else {
            continue;
        };
        let path = root.join(folder);
        let files = read_plan_files(&path).map_err(|error| RemoteError::copy(&path, error))?;
        client.put_files(folder, &files)?;
    }
    Ok(())
}

/// Replaces a successful `plan` handoff's output and keeps its working copy.
pub(crate) fn finish_plan(
    client: &Client<'_>,
    server: &Server,
    home: &Path,
    args: &[String],
    printed: Printed,
) -> Result<Printed, RemoteError> {
    if printed.code != 0 || asks_for_no_copy(args) {
        return Ok(printed);
    }
    let Some(handoff) = parse_handoff(&printed.stdout) else {
        return Ok(printed);
    };
    if !is_plain_name(&handoff.folder) {
        return Ok(printed);
    }
    let files = client.files(&handoff.folder)?;
    let copy_path = work_root(server, home).join(&handoff.folder);
    write_copy(&copy_path, &files)?;
    let copy_text = copy_path.display().to_string();
    let mut stdout = printed.stdout.replace(&handoff.server_path, &copy_text);
    remove_claude_line(&mut stdout);
    Ok(Printed { stdout, ..printed })
}

/// The root folder holding one server's working copies under `home`.
fn work_root(server: &Server, home: &Path) -> PathBuf {
    home.join(".osq")
        .join("remote")
        .join(server.host_folder())
        .join(server.project())
}

/// The working copy folder names under `root`, sorted.
fn working_copies(root: &Path) -> Result<Vec<String>, RemoteError> {
    let entries = match fs::read_dir(root) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(RemoteError::copy(root, error)),
    };
    let mut names = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|error| RemoteError::copy(root, error))?;
        let kind = entry
            .file_type()
            .map_err(|error| RemoteError::copy(root, error))?;
        if kind.is_dir() {
            names.push(entry.file_name().to_string_lossy().into_owned());
        }
    }
    names.sort();
    Ok(names)
}

/// Replaces the files of `copy_path` with exactly `files`.
fn write_copy(copy_path: &Path, files: &BTreeMap<String, String>) -> Result<(), RemoteError> {
    fs::create_dir_all(copy_path).map_err(|error| RemoteError::copy(copy_path, error))?;
    replace_plan_files(copy_path, files).map_err(|error| match error {
        PlanFileError::Outside(_) => RemoteError::new(error.to_string()),
        other => RemoteError::copy(copy_path, other),
    })
}

/// Whether the arguments keep the plan from making a working copy.
fn asks_for_no_copy(args: &[String]) -> bool {
    args.iter()
        .any(|argument| matches!(argument.as_str(), "-p" | "--print" | "--run"))
}

/// The server folder path and change folder of the first handoff line.
fn parse_handoff(text: &str) -> Option<Handoff> {
    for line in text.lines() {
        let Some(marker_at) = line.find(HANDOFF_MARKER) else {
            continue;
        };
        let server_path = &line[..marker_at];
        let after = &line[marker_at + HANDOFF_MARKER.len()..];
        let next_at = after.find(HANDOFF_NEXT)?;
        let folder = &after[..next_at];
        if server_path.is_empty() || folder.is_empty() {
            return None;
        }
        return Some(Handoff {
            server_path: server_path.to_owned(),
            folder: folder.to_owned(),
        });
    }
    None
}

/// Whether `folder` is one plain name inside the working copy root.
fn is_plain_name(folder: &str) -> bool {
    !folder.is_empty()
        && folder != "."
        && folder != ".."
        && !folder.starts_with('-')
        && !folder.contains(['/', '\\', '\0'])
}

/// Removes the handoff's last line about Claude Code, when it has one.
fn remove_claude_line(text: &mut String) {
    let Some(start) = text.rfind(CLAUDE_LINE) else {
        return;
    };
    let end = text[start + 1..]
        .find('\n')
        .map_or(text.len(), |offset| start + 1 + offset + 1);
    text.replace_range(start..end, "");
}
