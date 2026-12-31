//! The worktree copy's approval and provenance records.

use std::path::Path;

use osq_kernel_storage::{ChangeState, StateRecord};
use osq_kernel_vcs::{GitVcs, Vcs};

/// Writes the approval, base and approver records into `folder`.
///
/// # Errors
///
/// Returns the display of the first git or file error.
///
/// Implements: rust-approve/worktree-approval
/// Implements: rust-storage/marker-writes
pub(crate) fn write(
    folder: &Path,
    seal: &str,
    base: Option<&str>,
    vcs: &GitVcs,
) -> Result<(), String> {
    let state = ChangeState::at(folder);
    state
        .write(StateRecord::Approval, &format!("{seal}\n"))
        .map_err(|error| error.to_string())?;
    state
        .write(
            StateRecord::Base,
            &format!("{}\n", base.unwrap_or_default()),
        )
        .map_err(|error| error.to_string())?;
    state
        .write(StateRecord::Approver, &approver(vcs)?)
        .map_err(|error| error.to_string())
}

/// Writes the approval and approver records into a stacked copy, no base record.
///
/// # Errors
///
/// Returns the display of the first git or file error.
///
/// Implements: rust-approve/stacked-approval
/// Implements: rust-storage/marker-writes
pub(crate) fn write_stacked(folder: &Path, seal: &str, vcs: &GitVcs) -> Result<(), String> {
    let state = ChangeState::at(folder);
    state
        .write(StateRecord::Approval, &format!("{seal}\n"))
        .map_err(|error| error.to_string())?;
    state
        .write(StateRecord::Approver, &approver(vcs)?)
        .map_err(|error| error.to_string())
}

/// The approver line, `<name> <<email>>` with each value empty when unset.
fn approver(vcs: &GitVcs) -> Result<String, String> {
    let name = vcs
        .config_value("user.name")
        .map_err(|error| error.to_string())?
        .unwrap_or_default();
    let email = vcs
        .config_value("user.email")
        .map_err(|error| error.to_string())?
        .unwrap_or_default();
    Ok(format!("{name} <{email}>\n"))
}
