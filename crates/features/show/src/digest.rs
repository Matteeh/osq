//! The approval digest lines of an unapproved change.

mod section;

use osq_core::NoticeLimits;
use osq_kernel_specs::Notices;
use osq_kernel_storage::Location;

use crate::model::Change;

pub(crate) use section::{
    Digest, DigestCapability, DigestDecision, DigestTask, Flag, build, lines,
};

/// The notices of an active unapproved change, or none for another change.
pub(crate) fn notices(change: &Change, limits: &NoticeLimits) -> Option<Notices> {
    if change.location != Location::Active || change.approved_hash.is_some() {
        return None;
    }
    let root = section::project_root(change)?;
    Some(osq_kernel_specs::read_notices(&root, &change.path, limits))
}

/// The digest text and the proposal's human steps for an unapproved change.
pub(crate) fn review(change: &Change) -> Option<(String, String)> {
    let built = build(change)?;
    Some((
        section::text(&built.digest),
        built.digest.human_steps.clone(),
    ))
}
