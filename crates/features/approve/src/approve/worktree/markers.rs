//! The worktree copy's `.run` approval and provenance lines.

use std::fs;
use std::path::Path;

use osq_kernel_storage::write_durable;
use osq_kernel_vcs::{GitVcs, Vcs};

/// Writes `.run/approved`, `.run/base` and `.run/approver` into `folder`.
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
    let run = folder.join(".run");
    fs::create_dir_all(&run).map_err(|error| error.to_string())?;
    write_durable(&run.join("approved"), format!("{seal}\n").as_bytes())
        .map_err(|error| error.to_string())?;
    write_durable(
        &run.join("base"),
        format!("{}\n", base.unwrap_or_default()).as_bytes(),
    )
    .map_err(|error| error.to_string())?;
    write_durable(&run.join("approver"), approver(vcs)?.as_bytes())
        .map_err(|error| error.to_string())
}

/// Writes `.run/approved` and `.run/approver` into a stacked copy, no `.run/base`.
///
/// # Errors
///
/// Returns the display of the first git or file error.
///
/// Implements: rust-approve/stacked-approval
/// Implements: rust-storage/marker-writes
pub(crate) fn write_stacked(folder: &Path, seal: &str, vcs: &GitVcs) -> Result<(), String> {
    let run = folder.join(".run");
    fs::create_dir_all(&run).map_err(|error| error.to_string())?;
    write_durable(&run.join("approved"), format!("{seal}\n").as_bytes())
        .map_err(|error| error.to_string())?;
    write_durable(&run.join("approver"), approver(vcs)?.as_bytes())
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
