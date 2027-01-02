//! What one file event path means for change news.
//!
//! Implements: rust-loop/change-news

use std::path::{Component, Path, PathBuf};

use osq_kernel_storage::is_state_bookkeeping;

/// What one path gives the news reader.
pub(crate) enum PathNews {
    /// The path belongs to the change with this id.
    Change(u64),
    /// The path may have changed anything, so the item is empty.
    Anything,
    /// The path gives no news.
    Nothing,
}

/// Reads what one event path means in the watches' folders.
pub(crate) fn meaning(
    path: &Path,
    openspec: &Path,
    change_folders: &[PathBuf],
    tree_record: Option<&Path>,
    state: Option<&Path>,
) -> PathNews {
    if state.is_some_and(|folder| path.parent() == Some(folder)) {
        return folder_news(path);
    }
    if is_state_bookkeeping(path) {
        return PathNews::Nothing;
    }
    if let Some(record) = tree_record
        && record
            .parent()
            .is_some_and(|folder| path.parent() == Some(folder))
    {
        return if path == record {
            PathNews::Anything
        } else {
            PathNews::Nothing
        };
    }
    for folder in change_folders {
        if path.starts_with(folder) {
            return folder_news(folder);
        }
    }
    match path.strip_prefix(openspec) {
        Ok(relative) => change_folder_news(relative),
        Err(_) => PathNews::Nothing,
    }
}

/// Reads what the name of a change's folder, or of its wake file, gives.
fn folder_news(folder: &Path) -> PathNews {
    match folder
        .file_name()
        .and_then(|name| name.to_str())
        .and_then(leading_id)
    {
        Some(id) => PathNews::Change(id),
        None => PathNews::Anything,
    }
}

/// Reads what a path below `openspec` means.
fn change_folder_news(relative: &Path) -> PathNews {
    let mut parts = relative.components();
    let Some(Component::Normal(first)) = parts.next() else {
        return PathNews::Anything;
    };
    if first != "changes" {
        return PathNews::Anything;
    }
    let Some(Component::Normal(second)) = parts.next() else {
        return PathNews::Anything;
    };
    let folder = if second == "archive" || second == "rejected" {
        match parts.next() {
            Some(Component::Normal(name)) => name,
            _ => return PathNews::Anything,
        }
    } else {
        second
    };
    match folder.to_str().and_then(leading_id) {
        Some(id) => PathNews::Change(id),
        None => PathNews::Anything,
    }
}

/// The number a change folder's name starts with, or none without one.
fn leading_id(name: &str) -> Option<u64> {
    let digits: String = name.chars().take_while(char::is_ascii_digit).collect();
    if digits.is_empty() {
        return None;
    }
    digits.parse().ok()
}
