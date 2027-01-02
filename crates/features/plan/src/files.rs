//! The plan file operations on a change that waits for approval.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use osq_core::{Access, Call, FeatureError, Operation, Reply};
use osq_kernel_config::load_config;
use osq_kernel_storage::{
    ChangeEntry, Location, PlanFileError, awaits_approval, delete_plan_file, find_change,
    list_changes, list_plan_files, list_tree_changes, read_plan_file, read_plan_files,
    replace_plan_files, write_plan_file,
};
use serde_json::{Value, json};

use crate::{run, trees};

/// The description of the `change` input every operation takes.
const CHANGE: &str = "the change's id or full folder name";
/// The description of the `path` input.
const PATH: &str = "the file's path inside the change folder";
/// The description of the `text` input.
const TEXT: &str = "the text to write";
/// The description of the `old_text` input.
const OLD_TEXT: &str = "the text to replace";
/// The description of the `new_text` input.
const NEW_TEXT: &str = "the replacement text";
/// The description of the `files` input.
const FILES: &str = "the files to keep, by path to text";

/// The five operations, each marked as a tool and without a path, then the two
/// set operations, which are no tools.
///
/// Implements: rust-plan/plan-file-operations
/// Implements: rust-plan/plan-file-set-operations
pub(crate) fn operations() -> Vec<Operation> {
    vec![
        Operation::new("list_files", "List every file in a change folder")
            .with_access(Access::Read)
            .with_input("change", CHANGE)
            .as_tool(),
        Operation::new("read_file", "Read one file in a change folder")
            .with_access(Access::Read)
            .with_input("change", CHANGE)
            .with_input("path", PATH)
            .as_tool(),
        Operation::new("write_file", "Write one file in a change folder")
            .with_access(Access::Plan)
            .with_input("change", CHANGE)
            .with_input("path", PATH)
            .with_input("text", TEXT)
            .as_tool(),
        Operation::new(
            "edit_file",
            "Replace one exact occurrence in a change folder file",
        )
        .with_access(Access::Plan)
        .with_input("change", CHANGE)
        .with_input("path", PATH)
        .with_input("old_text", OLD_TEXT)
        .with_input("new_text", NEW_TEXT)
        .as_tool(),
        Operation::new("delete_file", "Delete one file from a change folder")
            .with_access(Access::Plan)
            .with_input("change", CHANGE)
            .with_input("path", PATH)
            .as_tool(),
        Operation::new("read_files", "Read every file in a change folder")
            .with_access(Access::Read)
            .with_input("change", CHANGE),
        Operation::new("replace_files", "Replace every file in a change folder")
            .with_access(Access::Plan)
            .with_input("change", CHANGE)
            .with_input("files", FILES),
        Operation::new(
            "start_change",
            "Start a new change from a title and a brief",
        )
        .with_access(Access::Plan)
        .at_path("new-change")
        .with_input("title", "a few words that name the change")
        .with_input("brief", "what should be different afterwards, and why")
        .as_tool(),
        Operation::new(
            "talk",
            "Read what a person and the planner said about a plan",
        )
        .with_access(Access::Read)
        .at_path("changes/{change}/talk")
        .with_input("change", CHANGE),
    ]
}

/// Answers one of the operations, refusing an unknown one.
///
/// # Errors
///
/// Returns [`FeatureError::unknown_operation`] for another operation, and the
/// refusals "Plan file operations" gives for a missing input, an approved
/// change, an unmatched change, or a refused file operation.
///
/// Implements: rust-plan/plan-file-operations
/// Implements: rust-plan/plan-file-set-operations
pub(crate) fn call(call: &Call) -> Result<Reply, FeatureError> {
    match call.operation.as_str() {
        "list_files" => list_files(call),
        "read_file" => read_file(call),
        "write_file" => write_file(call),
        "edit_file" => edit_file(call),
        "delete_file" => delete_file(call),
        "read_files" => read_files(call),
        "replace_files" => replace_files(call),
        "talk" => run::talk(call),
        _ => Err(FeatureError::unknown_operation(call.operation.as_str())),
    }
}

/// Lists the sorted plan files of one change folder.
///
/// Implements: rust-plan/plan-file-operations
fn list_files(call: &Call) -> Result<Reply, FeatureError> {
    let change = string(call, "change")?;
    let folder = resolve(&call.root, &call.operation, change)?;
    let files = list_plan_files(&folder.path).map_err(|error| storage_error(&error))?;
    Ok(text_reply(files.join("\n")))
}

/// Reads one plan file of one change folder unchanged.
///
/// Implements: rust-plan/plan-file-operations
fn read_file(call: &Call) -> Result<Reply, FeatureError> {
    let change = string(call, "change")?;
    let path = string(call, "path")?;
    let folder = resolve(&call.root, &call.operation, change)?;
    let text = read_plan_file(&folder.path, path).map_err(|error| storage_error(&error))?;
    Ok(text_reply(text))
}

/// Writes one plan file of one change folder and answers its byte count.
///
/// Implements: rust-plan/plan-file-operations
fn write_file(call: &Call) -> Result<Reply, FeatureError> {
    let change = string(call, "change")?;
    let path = string(call, "path")?;
    let text = string(call, "text")?;
    let folder = resolve(&call.root, &call.operation, change)?;
    write_plan_file(&folder.path, path, text).map_err(|error| storage_error(&error))?;
    Ok(text_reply(format!("wrote {path} ({} bytes)", text.len())))
}

/// Replaces one exact occurrence in a plan file, changing nothing otherwise.
///
/// Implements: rust-plan/plan-file-operations
fn edit_file(call: &Call) -> Result<Reply, FeatureError> {
    let change = string(call, "change")?;
    let path = string(call, "path")?;
    let old_text = string(call, "old_text")?;
    let new_text = string(call, "new_text")?;
    if old_text.is_empty() {
        return Err(FeatureError::usage(
            call.operation.as_str(),
            "old_text is empty",
        ));
    }
    let folder = resolve(&call.root, &call.operation, change)?;
    let text = read_plan_file(&folder.path, path).map_err(|error| storage_error(&error))?;
    let count = text.matches(old_text).count();
    if count == 0 {
        return Err(FeatureError::conflict(format!(
            "old_text not found in {path}"
        )));
    }
    if count > 1 {
        return Err(FeatureError::conflict(format!(
            "old_text occurs {count} times in {path}"
        )));
    }
    let updated = text.replacen(old_text, new_text, 1);
    write_plan_file(&folder.path, path, &updated).map_err(|error| storage_error(&error))?;
    Ok(text_reply(format!("edited {path}")))
}

/// Deletes one plan file of one change folder.
///
/// Implements: rust-plan/plan-file-operations
fn delete_file(call: &Call) -> Result<Reply, FeatureError> {
    let change = string(call, "change")?;
    let path = string(call, "path")?;
    let folder = resolve(&call.root, &call.operation, change)?;
    delete_plan_file(&folder.path, path).map_err(|error| storage_error(&error))?;
    Ok(text_reply(format!("deleted {path}")))
}

/// Reads every plan file of one change folder, with the folder's name.
///
/// Implements: rust-plan/plan-file-set-operations
fn read_files(call: &Call) -> Result<Reply, FeatureError> {
    let change = string(call, "change")?;
    let folder = resolve(&call.root, &call.operation, change)?;
    let files = read_plan_files(&folder.path).map_err(|error| storage_error(&error))?;
    Ok(Reply::json(json!({"folder": folder.name, "files": files})))
}

/// Replaces every plan file of one change folder and answers their count.
///
/// Implements: rust-plan/plan-file-set-operations
fn replace_files(call: &Call) -> Result<Reply, FeatureError> {
    let change = string(call, "change")?;
    let files = files_input(call)?;
    let folder = resolve(&call.root, &call.operation, change)?;
    replace_plan_files(&folder.path, &files).map_err(|error| storage_error(&error))?;
    Ok(Reply::json(
        json!({"folder": folder.name, "files": files.len()}),
    ))
}

/// Reads the `files` input as an object of path to text, or refuses it.
///
/// Implements: rust-plan/plan-file-set-operations
fn files_input(call: &Call) -> Result<BTreeMap<String, String>, FeatureError> {
    let Some(object) = call.input.get("files").and_then(Value::as_object) else {
        return Err(FeatureError::usage(
            call.operation.as_str(),
            "files must be an object of path to text",
        ));
    };
    let mut files = BTreeMap::new();
    for (path, value) in object {
        let Some(text) = value.as_str() else {
            return Err(FeatureError::usage(
                call.operation.as_str(),
                "files must be an object of path to text",
            ));
        };
        files.insert(path.clone(), text.to_owned());
    }
    Ok(files)
}

/// Reads one named input as a string, or refuses with a usage error.
///
/// Implements: rust-plan/plan-file-operations
pub(crate) fn string<'a>(call: &'a Call, name: &str) -> Result<&'a str, FeatureError> {
    call.input.get(name).and_then(Value::as_str).ok_or_else(|| {
        FeatureError::usage(call.operation.as_str(), format!("{name} must be a string"))
    })
}

/// Answers with one JSON string.
///
/// Implements: rust-plan/plan-file-operations
fn text_reply(text: impl Into<String>) -> Reply {
    Reply::json(Value::String(text.into()))
}

/// Maps a storage refusal to not found for a missing file and conflict otherwise.
///
/// Implements: rust-plan/plan-file-operations
fn storage_error(error: &PlanFileError) -> FeatureError {
    let message = error.to_string();
    match error {
        PlanFileError::Missing(_) => FeatureError::not_found(message),
        PlanFileError::Outside(_) | PlanFileError::Io { .. } => FeatureError::conflict(message),
    }
}

/// A resolved change folder: its path and its own folder name.
struct Resolved {
    /// Where the change folder sits.
    path: PathBuf,
    /// The folder's own name, such as `001-demo`.
    name: String,
}

/// The folder of the unapproved change a call names.
///
/// # Errors
///
/// Returns the refusals of "Plan file operations" for the change.
///
/// Implements: rust-plan/plan-file-operations
pub(crate) fn change_folder(call: &Call) -> Result<PathBuf, FeatureError> {
    let change = string(call, "change")?;
    resolve(&call.root, &call.operation, change).map(|folder| folder.path)
}

/// Finds the change folder a selector names, refusing an approved or archived one.
///
/// Implements: rust-plan/plan-file-operations
fn resolve(root: &Path, operation: &str, selector: &str) -> Result<Resolved, FeatureError> {
    let entries = list_changes(root);
    let active_error = match find_change(&entries, selector, false, &[Location::Active]) {
        Ok(entry) => return ready(entry),
        Err(error) => error,
    };
    if let Ok(entry) = find_change(&entries, selector, false, &[Location::Archived]) {
        return Err(approved(&entry.folder));
    }
    let config =
        load_config(root).map_err(|error| FeatureError::failed(operation, error.to_string()))?;
    if config.vcs.enabled {
        let set = trees::list(root, &config, true)
            .map_err(|message| FeatureError::failed(operation, message))?;
        let entries = list_tree_changes(&set.trees);
        if let Ok(entry) = find_change(&entries, selector, false, &[Location::Active]) {
            return ready(entry);
        }
        if let Ok(entry) = find_change(&entries, selector, false, &[Location::Archived]) {
            return Err(approved(&entry.folder));
        }
    }
    Err(FeatureError::not_found(active_error.to_string()))
}

/// Gives a found active change's folder when it waits for approval.
///
/// Implements: rust-plan/plan-file-operations
fn ready(entry: &ChangeEntry) -> Result<Resolved, FeatureError> {
    if awaits_approval(&entry.path) {
        Ok(Resolved {
            path: entry.path.clone(),
            name: entry.folder.clone(),
        })
    } else {
        Err(approved(&entry.folder))
    }
}

/// Builds the refusal for an approved or archived change.
///
/// Implements: rust-plan/plan-file-operations
fn approved(folder: &str) -> FeatureError {
    FeatureError::conflict(format!(
        "change {folder} is approved; only an unapproved change's files move"
    ))
}
