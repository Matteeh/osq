//! The two git commands that reach another repository.

use crate::VcsError;
use crate::port::Push;

use super::GitVcs;

/// The environment every remote command sets so git never prompts.
const REMOTE_ENV: &[(&str, &str)] = &[("GIT_TERMINAL_PROMPT", "0")];

/// Fetches `branch` from `remote`, giving the commit `FETCH_HEAD` names.
pub(super) fn fetch_branch(vcs: &GitVcs, remote: &str, branch: &str) -> Result<String, VcsError> {
    let spec = format!("refs/heads/{branch}");
    vcs.write(&["fetch", "--no-tags", remote, &spec], REMOTE_ENV, None)?;
    let head = vcs.write(
        &["rev-parse", "--verify", "--quiet", "FETCH_HEAD"],
        REMOTE_ENV,
        None,
    )?;
    Ok(head.stdout.trim().to_owned())
}

/// Pushes `commit` to `branch` of `remote`, without forcing it.
pub(super) fn push_branch(
    vcs: &GitVcs,
    remote: &str,
    commit: &str,
    branch: &str,
) -> Result<Push, VcsError> {
    let spec = format!("{commit}:refs/heads/{branch}");
    let args = ["push", "--porcelain", remote, &spec];
    let output = vcs.run(&args, REMOTE_ENV, None)?;
    if rejected(&output.stdout) || rejected(&output.stderr) {
        return Ok(Push::Rejected);
    }
    if !output.success {
        return Err(VcsError::Failed {
            command: vcs.command_line(&args),
            output: format!("{}{}", output.stdout, output.stderr),
        });
    }
    Ok(Push::Done)
}

/// Whether a porcelain output line says the remote's branch holds other commits.
fn rejected(output: &str) -> bool {
    output
        .lines()
        .any(|line| line.starts_with('!') && line.contains("[rejected]"))
}
