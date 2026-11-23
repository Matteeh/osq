//! Running `vcs.prepare` once in the scratch tree.

use std::collections::BTreeMap;
use std::path::Path;

use osq_kernel_config::Timeouts;
use osq_kernel_harnesses::{VerifyRequest, run_verify};

/// Runs `command` in `worktree`, giving its output or error when it fails.
///
/// Implements: rust-plan/plan-run-worker
pub(crate) fn run(worktree: &Path, command: &str, timeouts: &Timeouts) -> Result<(), String> {
    let request = VerifyRequest {
        command: command.to_owned(),
        cwd: worktree.to_path_buf(),
        source_env: std::env::vars().collect::<BTreeMap<_, _>>(),
        configured_env: Vec::new(),
        agent_env: Vec::new(),
        change: None,
        diff: None,
        extra_env: BTreeMap::new(),
        timeout: Some(timeouts.verify_timeout),
        kill_grace: timeouts.harness_kill_grace,
    };
    let outcome = run_verify(&request).map_err(|error| error.to_string())?;
    if outcome.exit_code == 0 {
        return Ok(());
    }
    Err(outcome.output)
}
