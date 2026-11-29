//! The bridge commit a stacked sync merges in place of the default branch.

use osq_kernel_vcs::{GitVcs, Vcs, VcsError};

/// Builds the commit a sync merges in place of the default branch.
///
/// It reads rust-vcs `trailer_values(head, default_branch, "Osq-Head")` and
/// keeps each tip, once, in that order, whose `merge_base` with `head` exists
/// and is not an ancestor of `default_branch`. With no tip kept it gives
/// `default_branch` itself. Otherwise it gives the commit
/// `commit_tree(default_branch, default_branch, message, author, <kept tips>)`
/// writes, whose message is `osq: <id> bridge <default branch>`, a blank line
/// and `Osq-Change: <folder>`. No ref names the bridge: it is reached only as
/// a parent of the sync commit.
///
/// # Errors
///
/// Returns the [`VcsError`] a git read or the commit-tree write gives.
///
/// Implements: rust-sync/sync-bridge
pub fn sync_bridge(
    vcs: &GitVcs,
    default_branch: &str,
    head: &str,
    folder: &str,
    author: &str,
) -> Result<String, VcsError> {
    let tips = kept_tips(vcs, head, default_branch)?;
    if tips.is_empty() {
        return Ok(default_branch.to_owned());
    }
    let kept: Vec<&str> = tips.iter().map(String::as_str).collect();
    vcs.commit_tree(
        default_branch,
        default_branch,
        &bridge_message(folder, default_branch),
        author,
        &kept,
    )
}

/// Every landed tip, once, in order, that shares history with `head` off the
/// default branch.
fn kept_tips(vcs: &GitVcs, head: &str, default_branch: &str) -> Result<Vec<String>, VcsError> {
    let mut kept: Vec<String> = Vec::new();
    for tip in vcs.trailer_values(head, default_branch, "Osq-Head")? {
        if kept.contains(&tip) {
            continue;
        }
        let Some(base) = vcs.merge_base(head, &tip)? else {
            continue;
        };
        if vcs.is_ancestor(&base, default_branch)? {
            continue;
        }
        kept.push(tip);
    }
    Ok(kept)
}

/// The bridge commit's subject and change trailer.
fn bridge_message(folder: &str, default_branch: &str) -> String {
    let id = folder.split_once('-').map_or(folder, |(id, _)| id);
    format!("osq: {id} bridge {default_branch}\n\nOsq-Change: {folder}")
}
