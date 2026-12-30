//! The approval digest lines of an unapproved change.

mod section;

use std::path::Path;

use crate::model::Change;

pub(crate) use section::{
    Digest, DigestCapability, DigestDecision, DigestTask, Flag, build, lines,
};

/// Resolves a task's scope entries to project-relative file paths.
pub(crate) fn resolved_scope(root: &Path, scope: &[String]) -> Vec<String> {
    section::resolved_scope(root, scope)
}

/// The digest text and the proposal's human steps for an unapproved change.
pub(crate) fn review(change: &Change) -> Option<(String, String)> {
    let built = build(change)?;
    Some((
        section::text(&built.digest),
        built.digest.human_steps.clone(),
    ))
}
