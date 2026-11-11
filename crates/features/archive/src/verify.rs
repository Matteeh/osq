//! The archive's task and change verifies, recorded as TypeScript records them.

mod excerpt;
mod named;
mod record;
mod red;

use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use osq_core::FeatureError;
use osq_kernel_config::Config;
use osq_kernel_harnesses::{VerifyRequest, run_verify};
use osq_kernel_specs::{Frontmatter, js_trim, parse_frontmatter, read_proposal};
use osq_kernel_storage::ChangeSnapshot;

/// The command every failure names.
const COMMAND: &str = "archive";

/// The target of the proposal's verify and check.
const CHANGE: &str = "change";

/// The change's proposal, holding its verify and check commands.
const PROPOSAL: &str = "proposal.md";

/// One command the archive runs, its target and how a failure names it.
struct Step {
    /// The task id, or `change` for the proposal's commands.
    target: String,
    /// How the failure names the command.
    what: String,
    /// The command text, empty when it is not run.
    command: String,
}

/// Runs every task verify, then the proposal's verify and check.
///
/// # Errors
///
/// Returns a `Failed` error naming the first red, timed-out or unrunnable
/// command, after writing its log, `verify_ran` event, marker and `regressed`
/// event.
///
/// Implements: rust-archive/archive-verify
pub(crate) fn run(
    tree_root: &Path,
    change: &Path,
    snapshot: &ChangeSnapshot,
    config: &Config,
) -> Result<(), FeatureError> {
    for step in steps(change, snapshot) {
        if step.command.is_empty() {
            continue;
        }
        one(tree_root, change, &snapshot.folder, &step, config)?;
    }
    Ok(())
}

/// Every command in TypeScript's order, empty ones included.
///
/// Implements: rust-archive/archive-verify
fn steps(change: &Path, snapshot: &ChangeSnapshot) -> Vec<Step> {
    let mut steps: Vec<Step> = snapshot
        .tasks
        .iter()
        .map(|task| Step {
            target: task.id.to_string(),
            what: format!("verify of task {}", task.id),
            command: task.plan.verify.clone(),
        })
        .collect();
    let (verify, check) = proposal_commands(change);
    steps.push(Step {
        target: CHANGE.to_owned(),
        what: "change verify".to_owned(),
        command: verify,
    });
    if let Some(check) = check {
        steps.push(Step {
            target: CHANGE.to_owned(),
            what: "check".to_owned(),
            command: check,
        });
    }
    steps
}

/// The proposal's verify and trimmed check, read with the specs kernel.
///
/// Implements: rust-archive/archive-verify
fn proposal_commands(change: &Path) -> (String, Option<String>) {
    let path = change.join(PROPOSAL);
    let verify = read_proposal(&path)
        .map(|proposal| proposal.verify)
        .unwrap_or_default();
    let check = fs::read_to_string(&path)
        .ok()
        .and_then(|text| parse_frontmatter(&text).ok())
        .and_then(|frontmatter| check_field(&frontmatter));
    (verify, check)
}

/// Reads the trimmed `check` field of a proposal's frontmatter.
///
/// Implements: rust-archive/archive-verify
fn check_field(frontmatter: &Frontmatter) -> Option<String> {
    frontmatter
        .data
        .iter()
        .find(|(key, _)| key.as_str() == Some("check"))
        .and_then(|(_, value)| value.as_str())
        .map(js_trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

/// Runs one command and records it, stopping on a red, timed-out or unrunnable run.
///
/// Implements: rust-archive/archive-verify
/// Implements: rust-archive/missing-verify-paths
fn one(
    tree_root: &Path,
    change: &Path,
    folder: &str,
    step: &Step,
    config: &Config,
) -> Result<(), FeatureError> {
    let missing = named::missing(tree_root, &step.command);
    if !missing.is_empty() {
        let run = red::Missing {
            target: &step.target,
            command: &step.command,
            paths: &missing,
        };
        red::write_missing(change, &run).map_err(|error| failed(error.to_string()))?;
        return Err(failed(format_args!(
            "{folder}: {} names missing paths: {}",
            step.what,
            missing.join(", ")
        )));
    }
    let request = request(tree_root, change, &step.command, config);
    let (exit_code, timed_out, output, duration) = match run_verify(&request) {
        Ok(outcome) => (
            outcome.exit_code,
            outcome.timed_out,
            outcome.output,
            outcome.duration,
        ),
        Err(error) => (1, false, error.to_string(), Duration::ZERO),
    };
    let millis = u64::try_from(duration.as_millis()).unwrap_or(u64::MAX);
    let run = record::Run {
        exit_code,
        output: &output,
        millis,
    };
    let log = record::write(change, &step.target, &step.command, &run, &config.limits)
        .map_err(|error| failed(error.to_string()))?;
    if exit_code != 0 || timed_out {
        let red = red::Red {
            target: &step.target,
            command: &step.command,
            exit_code,
            output: &output,
            log: &log,
            millis,
        };
        red::write(change, &red, &config.limits).map_err(|error| failed(error.to_string()))?;
        return Err(failed(format_args!("{folder}: {} failed", step.what)));
    }
    Ok(())
}

/// The verify request for one archive command.
///
/// Implements: rust-archive/archive-verify
fn request(tree_root: &Path, change: &Path, command: &str, config: &Config) -> VerifyRequest {
    VerifyRequest {
        command: command.to_owned(),
        cwd: tree_root.to_path_buf(),
        source_env: std::env::vars().collect::<BTreeMap<_, _>>(),
        configured_env: Vec::new(),
        agent_env: Vec::new(),
        change: Some(absolute(change)),
        diff: None,
        extra_env: BTreeMap::new(),
        timeout: Some(config.timeouts.verify_timeout),
        kill_grace: config.timeouts.harness_kill_grace,
    }
}

/// The change folder's canonical path, falling back to the path it was given.
///
/// Implements: rust-archive/archive-verify
fn absolute(change: &Path) -> String {
    change
        .canonicalize()
        .unwrap_or_else(|_| PathBuf::from(change))
        .to_string_lossy()
        .into_owned()
}

/// Builds a `Failed` error for the archive command.
///
/// Implements: rust-archive/archive-verify
fn failed(message: impl fmt::Display) -> FeatureError {
    FeatureError::failed(COMMAND, message.to_string())
}
