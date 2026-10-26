//! Telling whether a failure records that the default branch's own verify is red.

use std::path::Path;

use osq_core::scope_covers_path;

use super::failure::ActiveChange;

/// The dead-marker reason that always means the default branch is red.
const BASELINE_RED: &str = "baseline_red";
/// The dead-marker and retry reason of a red change verify.
const CHANGE_VERIFY_RED: &str = "change_verify_red";
/// The dead-marker reason of a later death that may still carry a red verify.
const BLOCKED: &str = "blocked";

/// Whether one failure shows a red default branch from the change's own files.
///
/// Implements: rust-plan/red-default-branch
pub(super) fn shows(root: &Path, change: &ActiveChange, target: &str) -> bool {
    if target == "change" {
        return false;
    }
    let Some(task) = change
        .snapshot
        .tasks
        .iter()
        .find(|task| task.id.to_string() == target)
    else {
        return false;
    };
    if task.markers.regressed.is_some() {
        return false;
    }
    let Some(dead) = &task.markers.dead else {
        return false;
    };
    match dead.reason.as_str() {
        BASELINE_RED => true,
        CHANGE_VERIFY_RED => {
            let output = osq_kernel_storage::read_dead_output(&change.path, target);
            outside_scope(root, change, output.as_deref())
        }
        BLOCKED => {
            let context = osq_kernel_storage::read_retry_context(&change.path, target);
            context.reason.as_deref() == Some(CHANGE_VERIFY_RED)
                && outside_scope(root, change, context.output.as_deref())
        }
        _ => false,
    }
}

/// Whether an output names files that all exist outside the change's scope.
fn outside_scope(root: &Path, change: &ActiveChange, output: Option<&str>) -> bool {
    let Some(output) = output else {
        return false;
    };
    let paths = output_paths(root, output);
    !paths.is_empty() && paths.iter().all(|path| !covered(change, path))
}

/// Whether any task file's scope covers one project-relative path.
fn covered(change: &ActiveChange, path: &str) -> bool {
    let scope = change
        .snapshot
        .tasks
        .iter()
        .flat_map(|task| task.plan.scope.iter().cloned())
        .collect::<Vec<_>>();
    scope_covers_path(&scope, path)
}

/// The existing files an output names, once each, in their first order.
fn output_paths(root: &Path, output: &str) -> Vec<String> {
    let mut paths: Vec<String> = Vec::new();
    for token in output.split(|character: char| {
        character.is_whitespace() || matches!(character, '`' | '\'' | '"' | '(' | ')' | ',' | ':')
    }) {
        if !token.contains('/') {
            continue;
        }
        let Some(path) = normalize(token) else {
            continue;
        };
        if root.join(&path).is_file() && !paths.contains(&path) {
            paths.push(path);
        }
    }
    paths
}

/// Normalizes a token into a project-relative path, or none when it is not one.
fn normalize(token: &str) -> Option<String> {
    if token.starts_with('/') {
        return None;
    }
    let token = token.strip_prefix("./").unwrap_or(token);
    let mut segments: Vec<&str> = Vec::new();
    for segment in token.split('/') {
        match segment {
            "" | "." => {}
            ".." if segments.last().is_some_and(|last| *last != "..") => {
                segments.pop();
            }
            other => segments.push(other),
        }
    }
    if segments.is_empty() || segments.contains(&"..") {
        return None;
    }
    Some(segments.join("/"))
}
