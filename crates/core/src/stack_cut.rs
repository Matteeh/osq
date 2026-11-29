//! The pure rule deciding what a stacked approval does next.
//!
//! Core reads a `.run/stacked-on` file, the state of each dependency, and the
//! archives a dependency's branch already holds, and says whether the change
//! waits, halts, or cuts. It does no IO: the vcs kernel reads the files and
//! git, then calls [`decide_stack_cut`].
//!
//! Implements: rust-core/stack-cut-rule

use crate::event::RegressionReason;

/// One line of a `.run/stacked-on` file.
///
/// Implements: rust-core/stack-cut-rule
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StackedOnLine {
    /// The dependency's change folder.
    pub folder: String,
    /// The approved hash the line records.
    pub hash: String,
    /// The shared capabilities of an overlap line, absent for a declared one.
    pub overlap: Option<Vec<String>>,
}

/// The state of one dependency of a stacked approval.
///
/// Implements: rust-core/stack-cut-rule
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DependencyState {
    /// The dependency's archive is on the default branch.
    Landed,
    /// The dependency's branch holds its approved change, with this hash.
    Approved(String),
    /// The dependency's branch holds its archived change, with this hash.
    Archived(String),
    /// The dependency is not approved.
    Unapproved,
}

/// What a stacked approval does next.
///
/// Implements: rust-core/stack-cut-rule
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StackCut {
    /// Wait for its dependencies.
    Wait,
    /// Halt with a regression reason and a detail.
    Halt {
        /// Why the change halted.
        reason: RegressionReason,
        /// The halt's detail text.
        detail: String,
    },
    /// Cut at the given base.
    Cut {
        /// The commit or branch to cut from.
        base: String,
    },
}

/// Reads a `.run/stacked-on` file the way TypeScript's `parseStackedOn` does.
///
/// Each line, trimmed and split on runs of whitespace, gives a line when it
/// has at least two words: the folder and the hash. It is an overlap line
/// when its third word is `overlap` and a fourth word exists, whose
/// `,`-separated non-empty parts are the capabilities.
///
/// Implements: rust-core/stack-cut-rule
#[must_use]
pub fn parse_stacked_on(text: &str) -> Vec<StackedOnLine> {
    text.lines()
        .filter_map(|raw| {
            let words: Vec<&str> = raw.split_whitespace().collect();
            let folder = *words.first()?;
            let hash = *words.get(1)?;
            let overlap = match (words.get(2), words.get(3)) {
                (Some(&"overlap"), Some(capabilities)) => Some(
                    capabilities
                        .split(',')
                        .filter(|part| !part.is_empty())
                        .map(str::to_owned)
                        .collect(),
                ),
                _ => None,
            };
            Some(StackedOnLine {
                folder: folder.to_owned(),
                hash: hash.to_owned(),
                overlap,
            })
        })
        .collect()
}

/// Whether the rule keeps a line for the rest of the decision.
///
/// An overlap line whose change is unapproved is dropped. A declared line is
/// kept unless its change is unapproved or was approved again under another
/// hash, either of which halts the change.
fn is_kept(line: &StackedOnLine, state: &DependencyState) -> bool {
    if line.overlap.is_some() {
        return state != &DependencyState::Unapproved;
    }
    match state {
        DependencyState::Unapproved => false,
        DependencyState::Approved(hash) | DependencyState::Archived(hash) => hash == &line.hash,
        DependencyState::Landed => true,
    }
}

/// The `dependency_changed` halt of a declared line.
fn changed_halt(folder: &str, id: &str, rejected: bool) -> StackCut {
    let reason = if rejected {
        format!("{folder} was rejected or is no longer approved")
    } else {
        format!("{folder} was approved again after {id}")
    };
    StackCut::Halt {
        reason: RegressionReason::DependencyChanged,
        detail: format!("{reason}; approve {id} again"),
    }
}

/// The archive checks the rule makes, for the lines it keeps.
///
/// Each pair is an `Archived` candidate folder and another folder whose
/// archive the candidate's branch must hold: every other `Archived` folder
/// and every `Landed` overlap folder, candidates in line order.
///
/// Implements: rust-core/stack-cut-rule
#[must_use]
pub fn stack_archive_checks(
    lines: &[StackedOnLine],
    states: &[DependencyState],
) -> Vec<(String, String)> {
    let kept: Vec<(&StackedOnLine, &DependencyState)> = lines
        .iter()
        .zip(states)
        .filter(|item| is_kept(item.0, item.1))
        .collect();
    let mut pairs = Vec::new();
    for &(candidate, candidate_state) in &kept {
        if !matches!(candidate_state, DependencyState::Archived(_)) {
            continue;
        }
        for &(other, other_state) in &kept {
            if other.folder != candidate.folder
                && matches!(other_state, DependencyState::Archived(_))
            {
                pairs.push((candidate.folder.clone(), other.folder.clone()));
            }
        }
        for &(other, other_state) in &kept {
            if other.overlap.is_some() && matches!(other_state, DependencyState::Landed) {
                pairs.push((candidate.folder.clone(), other.folder.clone()));
            }
        }
    }
    pairs
}

/// The cut at the first archived candidate whose archive checks all hold.
fn archived_cut(
    lines: &[StackedOnLine],
    states: &[DependencyState],
    kept: &[(&StackedOnLine, &DependencyState)],
    held: &[(String, String)],
) -> Option<StackCut> {
    let checks = stack_archive_checks(lines, states);
    for &(candidate, candidate_state) in kept {
        if !matches!(candidate_state, DependencyState::Archived(_)) {
            continue;
        }
        let every_held = checks
            .iter()
            .filter(|(folder, _)| folder == &candidate.folder)
            .all(|pair| held.contains(pair));
        if every_held {
            return Some(StackCut::Cut {
                base: format!("osq/{}", candidate.folder),
            });
        }
    }
    None
}

/// The wait or `dependency_diverged` halt when no archived candidate holds all.
fn diverged_or_wait(kept: &[(&StackedOnLine, &DependencyState)], id: &str) -> StackCut {
    if kept.iter().any(|(line, _)| line.overlap.is_some()) {
        return StackCut::Wait;
    }
    let folders: Vec<&str> = kept
        .iter()
        .filter(|(_, state)| matches!(state, DependencyState::Archived(_)))
        .map(|(line, _)| line.folder.as_str())
        .collect();
    let joined = folders.join(" and ");
    StackCut::Halt {
        reason: RegressionReason::DependencyDiverged,
        detail: format!("{joined} archived on separate branches; land one and approve {id} again"),
    }
}

/// Decides what a stacked approval does next, as `decideStackCut` does.
///
/// `states` holds one state per line, in line order, and `held` lists the
/// pairs of [`stack_archive_checks`] whose candidate branch `osq/<candidate>`
/// holds the other change's archive.
///
/// Implements: rust-core/stack-cut-rule
#[must_use]
pub fn decide_stack_cut(
    id: &str,
    lines: &[StackedOnLine],
    states: &[DependencyState],
    default_branch: &str,
    held: &[(String, String)],
) -> StackCut {
    let mut kept: Vec<(&StackedOnLine, &DependencyState)> = Vec::new();
    for (line, state) in lines.iter().zip(states) {
        if line.overlap.is_some() {
            if is_kept(line, state) {
                kept.push((line, state));
            }
        } else {
            match state {
                DependencyState::Unapproved => {
                    return changed_halt(&line.folder, id, true);
                }
                DependencyState::Approved(hash) | DependencyState::Archived(hash)
                    if hash != &line.hash =>
                {
                    return changed_halt(&line.folder, id, false);
                }
                _ => kept.push((line, state)),
            }
        }
    }
    if kept
        .iter()
        .any(|(_, state)| matches!(state, DependencyState::Approved(_)))
    {
        return StackCut::Wait;
    }
    if kept
        .iter()
        .all(|(_, state)| matches!(state, DependencyState::Landed))
    {
        return StackCut::Cut {
            base: default_branch.to_owned(),
        };
    }
    archived_cut(lines, states, &kept, held).unwrap_or_else(|| diverged_or_wait(&kept, id))
}
