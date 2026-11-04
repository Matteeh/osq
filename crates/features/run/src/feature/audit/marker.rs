//! The scope-regression marker TypeScript's `buildScopeRegressionMarker` writes.

use std::fs;
use std::path::Path;

use osq_core::FeatureError;
use osq_kernel_config::Config;
use osq_kernel_storage::write_durable;

use super::json;
use super::label::Attribution;
use crate::feature::verdict;

/// The resolver version a current scope hash records.
pub(crate) const SCOPE_RESOLVER: i64 = 2;

/// One stale task's facts for its regression marker and event.
pub(crate) struct Stale<'a> {
    /// The regressed task.
    pub(crate) task: &'a str,
    /// The decorated differing paths.
    pub(crate) differing: &'a [String],
    /// Each decorated path and its writer.
    pub(crate) attribution: &'a [Attribution],
    /// The done marker's recorded hash.
    pub(crate) recorded_hash: &'a str,
    /// The tree's current scope hash.
    pub(crate) current_hash: &'a str,
    /// The task's verify command.
    pub(crate) command: &'a str,
    /// The verify's exit code.
    pub(crate) exit_code: i64,
    /// The verify's duration in seconds.
    pub(crate) duration: &'a str,
    /// Whether the verify timed out.
    pub(crate) timed_out: bool,
    /// Whether the verify passed.
    pub(crate) verification_passed: bool,
    /// The verify's full output.
    pub(crate) output: &'a str,
    /// The verify's change-relative log path.
    pub(crate) log: &'a str,
    /// The done marker's resolver version, or none when absent.
    pub(crate) recorded_resolver: Option<i64>,
}

/// Writes `.run/regressed/<task>.md` for one stale task.
///
/// Implements: rust-storage/marker-writes
pub(crate) fn write(folder: &Path, config: &Config, stale: &Stale<'_>) -> Result<(), FeatureError> {
    let dir = folder.join(".run").join("regressed");
    fs::create_dir_all(&dir).map_err(|error| failed(&dir, &error))?;
    let path = dir.join(format!("{}.md", stale.task));
    write_durable(&path, content(stale, config).as_bytes()).map_err(|error| failed(&path, &error))
}

/// The marker's full text, with its excerpt and resolver fields.
fn content(stale: &Stale<'_>, config: &Config) -> String {
    let resolver = stale
        .recorded_resolver
        .map_or_else(|| "null".to_owned(), |value| value.to_string());
    let mut lines = vec![
        String::from("---"),
        String::from("reason: scope_regression"),
        format!("task: {}", json::string(stale.task)),
        format!("recorded_hash: {}", json::string(stale.recorded_hash)),
        format!("current_hash: {}", json::string(stale.current_hash)),
        format!("verify_command: {}", json::string(stale.command)),
        format!("exit_code: {}", stale.exit_code),
        format!("duration: {}", stale.duration),
        format!("timed_out: {}", stale.timed_out),
        format!("verification_passed: {}", stale.verification_passed),
        format!("attribution: {}", json::attribution(stale.attribution)),
        format!("recorded_resolver: {resolver}"),
        format!("current_resolver: {SCOPE_RESOLVER}"),
        String::from("---"),
        format!("Task {} scope changed after completion:", stale.task),
    ];
    lines.extend(stale.differing.iter().map(|path| format!("- {path}")));
    lines.push(String::new());
    lines.push(verdict::excerpt(stale.output, stale.log, config));
    lines.push(String::new());
    lines.join("\n")
}

/// The resolver version a done marker records, or none when it records none.
pub(crate) fn recorded_resolver(folder: &Path, task: &str) -> Option<i64> {
    let text = fs::read_to_string(folder.join(".run").join("done").join(task)).ok()?;
    let frontmatter = text.strip_prefix("---\n")?.split_once("\n---\n")?.0;
    frontmatter.lines().find_map(|line| {
        line.strip_prefix("scope_resolver:")
            .and_then(|value| value.trim().parse().ok())
    })
}

/// Builds the failed error for a marker path that could not be written.
fn failed(path: &Path, error: &std::io::Error) -> FeatureError {
    FeatureError::failed("run", format!("cannot write {}: {error}", path.display()))
}
