//! The managed blocks `init` writes into a project's agent files.

use std::path::Path;

use osq_core::FeatureError;
use osq_core::{
    AGENTS_BLOCK, CLAUDE_PLAN_COMMAND, PLANNER_BLOCK, TraceabilityFile, apply_gitattributes_block,
    apply_rules_block, apply_traceability_block, managed_file, replace_managed_block,
    traceability_block,
};
use osq_kernel_specs::{read_decisions, render_rules_block};

use crate::files::{exists, read_text, write_file};
use crate::result::Scaffold;

/// The path of the managed Claude plan command.
pub(crate) const CLAUDE_PLAN_COMMAND_PATH: &str = ".claude/commands/osq-plan.md";
/// The path of the managed agents file.
const AGENTS_PATH: &str = "AGENTS.md";
/// The path of the managed planner file.
const PLANNER_PATH: &str = "PLANNER.md";
/// The title of a new agents file.
const AGENTS_TITLE: &str = "AGENTS";
/// The title of a new planner file.
const PLANNER_TITLE: &str = "Planning a change for osq";
/// The title of a new Claude plan command.
const CLAUDE_PLAN_COMMAND_TITLE: &str = "Plan a change with osq";

/// Writes `AGENTS.md` with the canonical managed block.
///
/// # Errors
///
/// Returns a `Failed` init error when the file cannot be written.
pub(crate) fn write_agents(root: &Path) -> Result<(), FeatureError> {
    write_managed(root, AGENTS_PATH, AGENTS_TITLE, AGENTS_BLOCK)
}

/// Writes `PLANNER.md` with the canonical managed block.
///
/// # Errors
///
/// Returns a `Failed` init error when the file cannot be written.
pub(crate) fn write_planner(root: &Path) -> Result<(), FeatureError> {
    write_managed(root, PLANNER_PATH, PLANNER_TITLE, PLANNER_BLOCK)
}

/// Writes the Claude plan command with its canonical managed block.
///
/// # Errors
///
/// Returns a `Failed` init error when the file cannot be written.
pub(crate) fn write_claude_plan_command(root: &Path) -> Result<(), FeatureError> {
    write_managed(
        root,
        CLAUDE_PLAN_COMMAND_PATH,
        CLAUDE_PLAN_COMMAND_TITLE,
        CLAUDE_PLAN_COMMAND,
    )
}

/// Writes one managed file, making it from its title when it is missing.
///
/// # Errors
///
/// Returns a `Failed` init error when the file cannot be written.
fn write_managed(
    root: &Path,
    relative: &str,
    title: &str,
    block: &str,
) -> Result<(), FeatureError> {
    let path = root.join(relative);
    let text = match read_text(&path) {
        Some(current) => replace_managed_block(&current, block),
        None => managed_file(title, block),
    };
    write_file(&path, &text)
}

/// Writes the project rules block the accepted ADRs expect, when it changes.
///
/// # Errors
///
/// Returns a `Failed` init error when `AGENTS.md` cannot be written.
pub(crate) fn write_project_rules(root: &Path, result: &mut Scaffold) -> Result<(), FeatureError> {
    let path = root.join(AGENTS_PATH);
    let existing = read_text(&path);
    let records = read_decisions(root, Path::new("decisions"), Path::new("openspec"));
    let block = render_rules_block(&records);
    if existing.is_none() && block.is_none() {
        return Ok(());
    }
    let existed = existing.is_some();
    let content = existing.unwrap_or_default();
    let next = apply_rules_block(&content, block.as_deref());
    if existed && next == content {
        return Ok(());
    }
    write_file(&path, &next)?;
    result.updated_project_rules = true;
    Ok(())
}

/// Writes the `.gitattributes` line-endings block, when it gives a text.
///
/// # Errors
///
/// Returns a `Failed` init error when `.gitattributes` cannot be written.
pub(crate) fn write_gitattributes(root: &Path, result: &mut Scaffold) -> Result<(), FeatureError> {
    let path = root.join(".gitattributes");
    let existing = read_text(&path).unwrap_or_default();
    let Some(next) = apply_gitattributes_block(&existing) else {
        return Ok(());
    };
    write_file(&path, &next)?;
    result.updated_gitattributes = true;
    Ok(())
}

/// Writes or removes the traceability blocks of `AGENTS.md` and `PLANNER.md`.
///
/// # Errors
///
/// Returns a `Failed` init error when a file cannot be written.
pub(crate) fn write_traceability(root: &Path, scope: Option<&str>) -> Result<(), FeatureError> {
    for (file, relative) in [
        (TraceabilityFile::Agents, AGENTS_PATH),
        (TraceabilityFile::Planner, PLANNER_PATH),
    ] {
        write_traceability_file(root, file, relative, scope)?;
    }
    Ok(())
}

/// Writes or removes one file's traceability block.
///
/// # Errors
///
/// Returns a `Failed` init error when the file cannot be written.
fn write_traceability_file(
    root: &Path,
    file: TraceabilityFile,
    relative: &str,
    scope: Option<&str>,
) -> Result<(), FeatureError> {
    let path = root.join(relative);
    let existing = read_text(&path);
    let block = scope.map(|scope| traceability_block(file, scope));
    if existing.is_none() && block.is_none() {
        return Ok(());
    }
    let content = existing.unwrap_or_default();
    let next = apply_traceability_block(&content, block.as_deref());
    if next == content {
        return Ok(());
    }
    write_file(&path, &next)
}

/// Writes the Claude plan command and records whether it existed before.
///
/// # Errors
///
/// Returns a `Failed` init error when the file cannot be written.
pub(crate) fn write_claude_and_record(
    root: &Path,
    result: &mut Scaffold,
) -> Result<(), FeatureError> {
    let existed = exists(&root.join(CLAUDE_PLAN_COMMAND_PATH));
    write_claude_plan_command(root)?;
    if existed {
        result
            .existing_files
            .push(CLAUDE_PLAN_COMMAND_PATH.to_owned());
    } else {
        result
            .created_files
            .push(CLAUDE_PLAN_COMMAND_PATH.to_owned());
    }
    Ok(())
}
