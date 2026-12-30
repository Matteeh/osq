//! The `report` command: reading the counted changes and writing the summary.
//!
//! Implements: rust-report/report-summary

mod arguments;
mod blocks;
mod counts;
mod coverage;
pub(crate) mod entries;
mod history;
mod history_json;
mod history_text;
mod js_number;
mod order;
mod output;
mod sizes;
mod sizes_text;
mod usage;
mod validation;

use std::path::Path;

use osq_core::{FeatureError, Output};
use osq_kernel_config::{Config, load_config};
use osq_kernel_vcs::project_git_root;
use serde_json::Value;

/// Everything one report reads before it writes its text or JSON.
struct Report {
    /// The root's configuration, for the limits the text uses.
    config: Config,
    /// The spec, task and completion counts.
    counts: counts::Counts,
    /// The history figures.
    history: history::History,
    /// The history blocks and sizes.
    blocks: blocks::Blocks,
    /// The task sizes.
    sizes: sizes::SizeMetrics,
    /// The validator run when one printed.
    validation: Option<validation::Validation>,
    /// The coverage figures.
    coverage: coverage::Coverage,
    /// The durations, tokens and planning sums.
    usage: usage::Usage,
}

/// Reads the report's inputs from one root.
///
/// # Errors
///
/// Returns a failed error for a refused `osq.toml` or a failing worktree
/// listing.
fn read(root: &Path) -> Result<Report, FeatureError> {
    let config = load_config(root).map_err(|error| failed(error.to_string()))?;
    let repo_root = project_git_root(root, &config).map_err(|error| failed(error.to_string()))?;
    let entries = entries::entries(root, &config, repo_root)?;
    Ok(Report {
        counts: counts::count(&entries),
        history: history::read(&entries),
        blocks: blocks::read(&entries),
        sizes: sizes::read(&entries),
        validation: validation::read(&entries),
        coverage: coverage::read(&entries, root),
        usage: usage::read(&entries),
        config,
    })
}

/// Builds the document `report --json` prints for one root.
///
/// # Errors
///
/// Returns a failed error for a refused `osq.toml` or a failing worktree
/// listing.
///
/// Implements: rust-report/report-operation
/// Implements: rust-report/report-summary
/// Implements: rust-report/report-usage
pub(crate) fn document(root: &Path) -> Result<Value, FeatureError> {
    let report = read(root)?;
    Ok(output::json(&report))
}

/// Runs `report` over one root with its already-read arguments.
///
/// # Errors
///
/// Returns a usage error for an argument other than `--json`, and a failed
/// error for a refused `osq.toml` or a failing worktree listing.
///
/// Implements: rust-report/report-arguments
/// Implements: rust-report/report-changes
/// Implements: rust-report/report-counts
/// Implements: rust-report/report-summary
/// Implements: rust-report/report-history
/// Implements: rust-report/report-validation
/// Implements: rust-report/report-coverage
/// Implements: rust-report/report-usage
/// Implements: rust-vcs/project-root-check
pub(crate) fn run(root: &Path, args: &[String]) -> Result<Output, FeatureError> {
    let json = arguments::parse(args)?;
    let report = read(root)?;
    let text = if json {
        let document = output::json(&report);
        serde_json::to_string_pretty(&document).expect("a report JSON value writes")
    } else {
        output::text(&report)
    };
    Ok(Output::text(text))
}

/// Builds the failed error for a report read.
pub(crate) fn failed(message: impl Into<String>) -> FeatureError {
    FeatureError::failed("report", message)
}
