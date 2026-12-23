//! The format step: each language's changed files formatted by its own command.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use osq_core::event::{Event, FormatRanData};
use osq_core::scope::{ChangedPath, PathChange, scope_covers_path};
use osq_core::{FeatureError, Language, language_of};
use osq_kernel_config::Config;
use osq_kernel_harnesses::{VerifyRequest, run_verify_recorded};
use osq_kernel_specs::TaskFile;
use osq_kernel_storage::ChangeEntry;

use super::{events, output, scope};

/// The paths a format run gets: the added or modified changed files that exist
/// in the working tree and the task's scope covers, sorted.
///
/// Implements: rust-run/format-step
#[must_use]
pub(crate) fn files(root: &Path, task_file: &TaskFile, changes: &[ChangedPath]) -> Vec<String> {
    let mut files: Vec<String> = changes
        .iter()
        .filter(|changed| matches!(changed.change, PathChange::Added | PathChange::Modified))
        .map(|changed| changed.path.replace('\\', "/"))
        .filter(|path| scope_covers_path(&task_file.scope, path))
        .filter(|path| root.join(path).is_file())
        .collect();
    files.sort();
    files.dedup();
    files
}

/// Formats the task's changed scoped files with each owning language's command.
///
/// # Errors
///
/// Returns a `Failed` error when a `format_ran` event cannot be appended.
///
/// Implements: rust-run/format-step
pub(crate) fn run(
    root: &Path,
    entry: &ChangeEntry,
    task: &str,
    config: &Config,
    files: &[String],
) -> Result<(), FeatureError> {
    let by_language = by_language(root, files);
    for language in Language::ALL {
        let Some(language_files) = by_language.get(&language) else {
            continue;
        };
        let Some(command) = config.format.command(language) else {
            continue;
        };
        format_language(root, entry, task, config, command, language_files)?;
    }
    Ok(())
}

/// Groups files by the language that owns them, checking the extension.
///
/// Implements: rust-run/format-step
fn by_language(root: &Path, files: &[String]) -> BTreeMap<Language, Vec<String>> {
    let mut grouped: BTreeMap<Language, Vec<String>> = BTreeMap::new();
    for file in files {
        let manifests = manifests(root, file);
        let Some(language) = language_of(file, &manifests) else {
            continue;
        };
        if !language.extensions().contains(&extension(file)) {
            continue;
        }
        grouped.entry(language).or_default().push(file.clone());
    }
    grouped
}

/// Runs one language's format command and appends its `format_ran` event.
///
/// A run that cannot start appends no event and changes nothing.
///
/// # Errors
///
/// Returns a `Failed` error when the event cannot be appended.
///
/// Implements: rust-run/format-step
fn format_language(
    root: &Path,
    entry: &ChangeEntry,
    task: &str,
    config: &Config,
    command: &str,
    files: &[String],
) -> Result<(), FeatureError> {
    let quoted: Vec<String> = files.iter().map(|file| format!("'{file}'")).collect();
    let resolved = command.replace("{files}", &quoted.join(" "));
    let request = VerifyRequest {
        command: resolved.clone(),
        cwd: root.to_path_buf(),
        source_env: std::env::vars().collect(),
        configured_env: Vec::new(),
        agent_env: Vec::new(),
        change: Some(scope::relative(root, &entry.path)),
        diff: std::env::var("OSQ_DIFF").ok(),
        extra_env: BTreeMap::new(),
        timeout: Some(config.timeouts.verify_timeout),
        kill_grace: config.timeouts.harness_kill_grace,
    };
    let record = record_path(entry, task);
    let Ok(outcome) = run_verify_recorded(&request, &record) else {
        return Ok(());
    };
    let tail = output::tail_verify_output(
        &outcome.output,
        config.limits.marker_output_lines,
        config.limits.marker_line_chars,
    );
    events::append(
        &entry.path,
        &format!("{task}.jsonl"),
        Event::FormatRan(FormatRanData {
            command: resolved,
            files: files.to_vec(),
            exit_code: i64::from(outcome.exit_code),
            duration: serde_json::Number::from(outcome.duration.as_secs()),
            timed_out: outcome.timed_out,
            output: (!tail.is_empty()).then_some(tail),
        }),
    )
}

/// The process record for a task's format run, beside the run lock.
///
/// Implements: rust-run/format-step
fn record_path(entry: &ChangeEntry, task: &str) -> PathBuf {
    entry
        .path
        .join(".run")
        .join("running")
        .join(format!("{task}.format.process.json"))
}

/// The manifests on disk from a file's folder up to the tree root.
///
/// Implements: rust-run/format-step
fn manifests(root: &Path, file: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut folder = Path::new(file).parent();
    while let Some(current) = folder {
        let folder_text = current.to_string_lossy().replace('\\', "/");
        for language in Language::ALL {
            for name in language.manifests() {
                if root.join(&folder_text).join(name).is_file() {
                    found.push(join(&folder_text, name));
                }
            }
        }
        folder = current.parent();
    }
    found
}

/// Joins a POSIX folder and file name.
///
/// Implements: rust-run/format-step
fn join(folder: &str, name: &str) -> String {
    if folder.is_empty() {
        name.to_owned()
    } else {
        format!("{folder}/{name}")
    }
}

/// The extension of a POSIX path, including its leading dot.
///
/// Implements: rust-run/format-step
// equivalent mutant: language_of returns None for a name whose only dot is leading, so dot > 0 and dot >= 0 agree here.
#[cfg_attr(docsrs, mutants::skip)]
fn extension(path: &str) -> &str {
    let base = path.rsplit_once('/').map_or(path, |(_, base)| base);
    match base.rfind('.') {
        Some(dot) if dot > 0 => &base[dot..],
        _ => "",
    }
}
