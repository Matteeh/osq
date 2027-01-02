//! Version control adapter: git reads and the commits osq alone writes.
//!
//! A kernel crate depends only on core and other kernel crates (ADR 022).

mod awaited;
mod dependency;
mod error;
mod git;
mod port;
mod project_root;
mod record;
mod stacked;

pub use awaited::{Awaited, AwaitedReads};
pub use dependency::{read_dependency_state, read_stack_cut};
pub use error::VcsError;
pub use git::GitVcs;
pub use git::trial_merge_form;
pub use port::{
    DiffStat, FastForward, Head, LineEnding, MergeOutcome, Push, StatusEntry, TrialMergeForm, Vcs,
    Worktree,
};
pub use project_root::{NestedRoot, project_git_root};
pub use record::append_tree_record;
pub use stacked::{expand_home, stacked_root};
