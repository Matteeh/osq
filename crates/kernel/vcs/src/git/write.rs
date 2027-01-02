//! Each branch, worktree, index and commit write's git arguments.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use osq_kernel_storage::{is_state_in_database, state_in_database};

use crate::VcsError;

use super::GitVcs;

/// Splits `Name <email>` into its name and email, keeping the whole string as
/// the name when it does not end in `<...>`.
fn parse_author(author: &str) -> (&str, &str) {
    if let Some(rest) = author.strip_suffix('>')
        && let Some((name, email)) = rest.split_once('<')
    {
        return (name.trim_end(), email);
    }
    (author, "")
}

/// Whether git is set to sign commits, though `commit-tree` ignores that.
fn sign_commits(vcs: &GitVcs) -> Result<bool, VcsError> {
    let value = vcs.read(&["config", "--type=bool", "--get", "commit.gpgSign"])?;
    Ok(value.is_some_and(|output| output.trim() == "true"))
}

/// The author's name and email as committer, when git cannot name a committer
/// of its own.
fn committer<'a>(vcs: &GitVcs, author: &'a str) -> Option<(&'a str, &'a str)> {
    if matches!(vcs.read(&["var", "GIT_COMMITTER_IDENT"]), Ok(None)) {
        Some(parse_author(author))
    } else {
        None
    }
}

/// Runs one commit command, giving it the author as committer when git has no
/// identity of its own.
fn commit_write(
    vcs: &GitVcs,
    args: &[&str],
    author: &str,
    extra_env: &[(&str, &str)],
    message: &str,
) -> Result<String, VcsError> {
    let mut env = extra_env.to_vec();
    if let Some((name, email)) = committer(vcs, author) {
        env.push(("GIT_COMMITTER_NAME", name));
        env.push(("GIT_COMMITTER_EMAIL", email));
    }
    let output = vcs.write(args, &env, Some(message))?;
    Ok(output.stdout)
}

/// Creates `name` at `base`.
pub(super) fn create_branch(vcs: &GitVcs, name: &str, base: &str) -> Result<(), VcsError> {
    vcs.write(&["branch", name, base], &[], None).map(|_| ())
}

/// Renames `from` to `to`.
pub(super) fn rename_branch(vcs: &GitVcs, from: &str, to: &str) -> Result<(), VcsError> {
    vcs.write(&["branch", "-m", from, to], &[], None)
        .map(|_| ())
}

/// Deletes `name`, never forcing a branch HEAD does not hold.
pub(super) fn delete_branch(vcs: &GitVcs, name: &str) -> Result<(), VcsError> {
    vcs.write(&["branch", "-d", name], &[], None).map(|_| ())
}

/// Adds a worktree at `path` for `branch`.
pub(super) fn worktree_add(vcs: &GitVcs, path: &str, branch: &str) -> Result<(), VcsError> {
    vcs.write(&["worktree", "add", path, branch], &[], None)
        .map(|_| ())
}

/// Removes the worktree at `path`.
pub(super) fn worktree_remove(vcs: &GitVcs, path: &str) -> Result<(), VcsError> {
    vcs.write(&["worktree", "remove", path], &[], None)
        .map(|_| ())
}

/// Drops git's records of worktrees whose folder no longer exists.
pub(super) fn worktree_prune(vcs: &GitVcs) -> Result<(), VcsError> {
    vcs.write(&["worktree", "prune"], &[], None).map(|_| ())
}

/// Stages exactly `paths`, deletions included.
pub(super) fn stage(vcs: &GitVcs, paths: &[&str]) -> Result<(), VcsError> {
    let paths = in_git(vcs, paths);
    if paths.is_empty() {
        return Ok(());
    }
    let mut args = vec!["add", "-A", "--"];
    args.extend_from_slice(&paths);
    vcs.write(&args, &[], None).map(|_| ())
}

/// The paths of `paths` that git keeps: all of them, or without osq's state
/// when a database keeps that.
fn in_git<'a>(vcs: &GitVcs, paths: &[&'a str]) -> Vec<&'a str> {
    let in_database = is_state_in_database(&vcs.root);
    paths
        .iter()
        .copied()
        .filter(|path| !in_database || state_in_database(&vcs.root.join(path)).is_none())
        .collect()
}

/// Whether `paths` hold nothing for a commit, as a commit of only records
/// does when a database keeps them.
fn nothing_to_commit(vcs: &GitVcs, paths: &[&str]) -> Result<bool, VcsError> {
    if !is_state_in_database(&vcs.root) {
        return Ok(false);
    }
    let mut args = vec!["status", "--porcelain", "--"];
    args.extend_from_slice(paths);
    Ok(paths.is_empty() || vcs.write(&args, &[], None)?.stdout.trim().is_empty())
}

/// Whether the index holds nothing for a commit, when a database keeps the
/// records that would have been in it. A merge that waits is something.
fn nothing_staged(vcs: &GitVcs) -> Result<bool, VcsError> {
    if !is_state_in_database(&vcs.root)
        || vcs
            .read(&["rev-parse", "-q", "--verify", "MERGE_HEAD"])?
            .is_some()
    {
        return Ok(false);
    }
    let staged = vcs.write(&["diff", "--cached", "--name-only"], &[], None)?;
    Ok(staged.stdout.trim().is_empty())
}

/// The arguments that stage `paths` before a commit of only those paths.
fn add_args<'a>(paths: &[&'a str]) -> Vec<&'a str> {
    let mut args = vec!["add", "--"];
    args.extend_from_slice(paths);
    args
}

/// The index file's path, resolved against the repository root.
fn index_path(vcs: &GitVcs) -> Result<PathBuf, VcsError> {
    let output = vcs.write(&["rev-parse", "--git-path", "index"], &[], None)?;
    Ok(vcs.root.join(output.stdout.trim()))
}

/// The given paths that exist in the working tree.
fn existing_paths<'a>(vcs: &GitVcs, paths: &[&'a str]) -> Vec<&'a str> {
    paths
        .iter()
        .copied()
        .filter(|path| vcs.root.join(path).symlink_metadata().is_ok())
        .collect()
}

/// The index file's bytes and modification time, or none when it is missing.
fn keep_index(file: &Path) -> Option<(Vec<u8>, SystemTime)> {
    let modified = fs::metadata(file).ok()?.modified().ok()?;
    let bytes = fs::read(file).ok()?;
    Some((bytes, modified))
}

/// Puts the index file back to its kept bytes and time, or removes it when it
/// held none.
fn restore_index(file: &Path, kept: Option<&(Vec<u8>, SystemTime)>) {
    let Some((bytes, modified)) = kept else {
        let _ = fs::remove_file(file);
        return;
    };
    if fs::write(file, bytes).is_err() {
        return;
    }
    let Ok(handle) = fs::OpenOptions::new().write(true).open(file) else {
        return;
    };
    let _ = handle.set_modified(*modified);
}

/// The arguments that commit `paths` only, or the index when there are none.
fn commit_args<'a>(author: &'a str, paths: &[&'a str]) -> Vec<&'a str> {
    let mut args = vec!["commit", author, "-F", "-"];
    if !paths.is_empty() {
        args.push("--only");
        args.push("--");
        args.extend_from_slice(paths);
    }
    args
}

/// Stages the given paths that exist, then commits only every given path.
fn stage_and_commit(
    vcs: &GitVcs,
    paths: &[&str],
    message: &str,
    author: &str,
) -> Result<(), VcsError> {
    let existing = existing_paths(vcs, paths);
    if !existing.is_empty() {
        vcs.write(&add_args(&existing), &[], None)?;
    }
    let author_arg = format!("--author={author}");
    let args = commit_args(&author_arg, paths);
    commit_write(vcs, &args, author, &[], message).map(|_| ())
}

/// Stages and commits only `paths`, and gives the new commit.
pub(super) fn commit(
    vcs: &GitVcs,
    paths: &[&str],
    message: &str,
    author: &str,
) -> Result<String, VcsError> {
    if paths.is_empty() {
        if nothing_staged(vcs)? {
            return head(vcs);
        }
        let author_arg = format!("--author={author}");
        let args = commit_args(&author_arg, paths);
        commit_write(vcs, &args, author, &[], message)?;
    } else {
        let paths = in_git(vcs, paths);
        if nothing_to_commit(vcs, &paths)? {
            return head(vcs);
        }
        let index = index_path(vcs)?;
        let kept = keep_index(&index);
        if let Err(error) = stage_and_commit(vcs, &paths, message, author) {
            restore_index(&index, kept.as_ref());
            return Err(error);
        }
    }
    head(vcs)
}

/// The commit that is checked out.
fn head(vcs: &GitVcs) -> Result<String, VcsError> {
    let head = vcs.write(&["rev-parse", "--verify", "HEAD"], &[], None)?;
    Ok(head.stdout.trim().to_owned())
}

/// The arguments that commit `tree` with its parents, `-S` when signing.
fn tree_args<'a>(
    tree: &'a str,
    parent: &'a str,
    extra_parents: &[&'a str],
    sign: bool,
) -> Vec<&'a str> {
    let mut args = vec!["commit-tree", tree, "-p", parent];
    for extra in extra_parents {
        args.push("-p");
        args.push(extra);
    }
    args.push("-F");
    args.push("-");
    if sign {
        args.push("-S");
    }
    args
}

/// Commits `source`'s tree with its parents, and gives the new commit.
pub(super) fn commit_tree(
    vcs: &GitVcs,
    source: &str,
    parent: &str,
    message: &str,
    author: &str,
    extra_parents: &[&str],
) -> Result<String, VcsError> {
    let sign = sign_commits(vcs)?;
    let tree = format!("{source}^{{tree}}");
    let args = tree_args(&tree, parent, extra_parents, sign);
    let (name, email) = parse_author(author);
    let env = [("GIT_AUTHOR_NAME", name), ("GIT_AUTHOR_EMAIL", email)];
    let output = commit_write(vcs, &args, author, &env, message)?;
    Ok(output.trim().to_owned())
}
