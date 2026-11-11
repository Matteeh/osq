//! Choosing the worktree rebuilds one pass reports.

use std::collections::BTreeMap;

use crate::worktrees::{WorktreeOutcome, WorktreeRebuild};

/// Gives the rebuilds a pass reports, remembering each folder's last display
/// so a branch that stays without a worktree is reported once.
///
/// A rebuild that is `Rebuilt` is always reported; any other rebuild is
/// reported only when its display differs from the one this loop last
/// reported for its folder. A folder the pass no longer lists is forgotten.
///
/// Implements: rust-loop/loop-pass
pub(crate) fn reported(
    previous: &mut BTreeMap<String, String>,
    rebuilds: Vec<WorktreeRebuild>,
) -> Vec<WorktreeRebuild> {
    let current: BTreeMap<String, String> = rebuilds
        .iter()
        .map(|rebuild| (rebuild.folder.clone(), rebuild.to_string()))
        .collect();
    let reported = rebuilds
        .into_iter()
        .filter(|rebuild| {
            rebuild.outcome == WorktreeOutcome::Rebuilt
                || previous.get(&rebuild.folder) != current.get(&rebuild.folder)
        })
        .collect();
    *previous = current;
    reported
}
