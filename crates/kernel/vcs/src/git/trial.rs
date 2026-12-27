//! The trial merge's git arguments, its form and its pure parsers.

use std::os::unix::process::CommandExt;
use std::process::Stdio;

use crate::VcsError;
use crate::port::{TrialMergeForm, Vcs};

use super::GitVcs;

/// The leading decimal digits of `text` and the rest after them.
fn take_number(text: &str) -> Option<(&str, &str)> {
    let end = text
        .bytes()
        .position(|byte| !byte.is_ascii_digit())
        .unwrap_or(text.len());
    if end == 0 {
        None
    } else {
        Some(text.split_at(end))
    }
}

/// The merge-tree form of `version_text`: `WriteTree` from git 2.38, `Older`
/// for any other text.
///
/// Implements: rust-vcs/trial-merge
#[must_use]
pub fn trial_merge_form(version_text: &str) -> TrialMergeForm {
    let trimmed = version_text.trim();
    let Some(rest) = trimmed.strip_prefix("git version ") else {
        return TrialMergeForm::Older;
    };
    let Some((major_text, rest)) = take_number(rest) else {
        return TrialMergeForm::Older;
    };
    let Some(rest) = rest.strip_prefix('.') else {
        return TrialMergeForm::Older;
    };
    let Some((minor_text, _)) = take_number(rest) else {
        return TrialMergeForm::Older;
    };
    let (Ok(major), Ok(minor)) = (major_text.parse::<u64>(), minor_text.parse::<u64>()) else {
        return TrialMergeForm::Older;
    };
    if major > 2 || (major == 2 && minor >= 38) {
        TrialMergeForm::WriteTree
    } else {
        TrialMergeForm::Older
    }
}

/// The non-empty paths, sorted and with repeats dropped.
fn unique_sorted(paths: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut paths: Vec<String> = paths.into_iter().filter(|path| !path.is_empty()).collect();
    paths.sort();
    paths.dedup();
    paths
}

/// The trimmed commit `rev` names, or none when no commit has that name.
pub(super) fn commit_of(vcs: &GitVcs, rev: &str) -> Result<Option<String>, VcsError> {
    let spec = format!("{rev}^{{commit}}");
    let output = vcs.read(&["rev-parse", "--verify", "--quiet", &spec])?;
    Ok(output
        .as_deref()
        .map(str::trim)
        .filter(|commit| !commit.is_empty())
        .map(str::to_owned))
}

/// The exit code of running `args` once more, with its output discarded.
fn exit_code(vcs: &GitVcs, args: &[&str]) -> Result<Option<i32>, VcsError> {
    let mut command = vcs.command(args);
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0);
    let status = command.status().map_err(|source| VcsError::Spawn {
        command: vcs.command_line(args),
        source,
    })?;
    Ok(status.code())
}

/// Runs the newer `--write-tree` form and gives its conflicted paths.
fn write_tree(vcs: &GitVcs, ours: &str, theirs: &str) -> Result<Vec<String>, VcsError> {
    let args = [
        "merge-tree",
        "--write-tree",
        "--name-only",
        "--no-messages",
        "-z",
        ours,
        theirs,
    ];
    let output = vcs.run(&args, &[], None)?;
    if output.success {
        return Ok(Vec::new());
    }
    if exit_code(vcs, &args)? != Some(1) {
        return Err(VcsError::Failed {
            command: vcs.command_line(&args),
            output: format!("{}{}", output.stdout, output.stderr),
        });
    }
    Ok(unique_sorted(
        output.stdout.split('\0').skip(1).map(str::to_owned),
    ))
}

/// One section of the older form's output: its header and its indented lines.
struct Section {
    /// The unindented line that started the section.
    header: String,
    /// Every later line until the next section.
    lines: Vec<String>,
}

/// Whether an unindented line starts a section of the older form's output.
fn is_section_header(line: &str) -> bool {
    line.starts_with("merged")
        || line.starts_with("added in ")
        || line.starts_with("removed in ")
        || line.starts_with("changed in ")
}

/// The sections of the older form's output.
fn sections(output: &str) -> Vec<Section> {
    let mut sections: Vec<Section> = Vec::new();
    for line in output.split('\n') {
        if line.is_empty() {
            continue;
        }
        if !line.starts_with(' ') && is_section_header(line) {
            sections.push(Section {
                header: line.to_owned(),
                lines: Vec::new(),
            });
        } else if let Some(section) = sections.last_mut() {
            section.lines.push(line.to_owned());
        }
    }
    sections
}

/// The next whitespace-separated field and the rest after it.
fn take_field(text: &str) -> Option<(&str, &str)> {
    let text = text.trim_start();
    if text.is_empty() {
        return None;
    }
    let end = text
        .bytes()
        .position(|byte| byte.is_ascii_whitespace())
        .unwrap_or(text.len());
    Some(text.split_at(end))
}

/// A metadata line's path, such as the `a.txt` in `  our 100644 <sha> a.txt`.
fn metadata_path(line: &str) -> Option<String> {
    if !line.starts_with(char::is_whitespace) {
        return None;
    }
    let (role, rest) = take_field(line)?;
    if !matches!(role, "base" | "our" | "their" | "result") {
        return None;
    }
    let (mode, rest) = take_field(rest)?;
    if !mode.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let (_, rest) = take_field(rest)?;
    let path = rest.trim_start();
    if path.is_empty() {
        None
    } else {
        Some(path.to_owned())
    }
}

/// The paths the older form marks conflicted, in either conflict form.
fn older_conflicted_paths(output: &str) -> Vec<String> {
    let mut paths = Vec::new();
    for section in sections(output) {
        let conflicted = section.header.starts_with("removed in")
            || section
                .lines
                .iter()
                .any(|line| line.starts_with("+<<<<<<< .our"));
        if !conflicted {
            continue;
        }
        paths.extend(section.lines.iter().filter_map(|line| metadata_path(line)));
    }
    unique_sorted(paths)
}

/// Runs the older `merge-tree <base> <ours> <theirs>` form for every base and
/// gives the paths that conflict for all of them.
fn older(vcs: &GitVcs, ours: &str, theirs: &str) -> Result<Vec<String>, VcsError> {
    let Some(output) = vcs.read(&["merge-base", "--all", ours, theirs])? else {
        return Ok(Vec::new());
    };
    let bases: Vec<&str> = output
        .lines()
        .map(str::trim)
        .filter(|base| !base.is_empty())
        .collect();
    let mut common: Option<Vec<String>> = None;
    for base in bases {
        let args = ["merge-tree", base, ours, theirs];
        let output = vcs.run(&args, &[], None)?;
        if !output.success {
            return Err(VcsError::Failed {
                command: vcs.command_line(&args),
                output: format!("{}{}", output.stdout, output.stderr),
            });
        }
        let paths = older_conflicted_paths(&output.stdout);
        common = Some(match common {
            Some(previous) => previous
                .into_iter()
                .filter(|path| paths.contains(path))
                .collect(),
            None => paths,
        });
    }
    Ok(common.unwrap_or_default())
}

/// The paths, sorted and each once, that merging `theirs` into `ours` would
/// leave conflicted, writing nothing.
///
/// Implements: rust-vcs/trial-merge
pub(super) fn trial_merge(vcs: &GitVcs, ours: &str, theirs: &str) -> Result<Vec<String>, VcsError> {
    let form = *vcs.trial_form.get_or_init(|| match vcs.version() {
        Ok(Some(version)) => trial_merge_form(&version),
        Ok(None) | Err(_) => TrialMergeForm::Older,
    });
    match form {
        TrialMergeForm::WriteTree => write_tree(vcs, ours, theirs),
        TrialMergeForm::Older => older(vcs, ours, theirs),
    }
}
