//! The one validator-failing item of the archived changes.

use osq_kernel_storage::{ChangeSnapshot, ValidatorFailing};

use crate::groups::change_id;
use crate::needs::{Item, Kind, ValidatorFacts};

/// The validator-failing item for the picked run and its change snapshot.
///
/// Implements: rust-inbox/validator-failing-item
pub(crate) fn item(record: &ValidatorFailing, snapshot: &ChangeSnapshot) -> Item {
    let id = change_id(snapshot);
    let title = snapshot
        .title
        .clone()
        .unwrap_or_else(|| snapshot.folder.clone());
    let facts = ValidatorFacts {
        outcome: record.outcome.as_str().to_owned(),
        runs: record.runs,
        error: record.error.clone(),
    };
    Item::new(
        &id,
        &title,
        None,
        Kind::ValidatorFailing(facts),
        format!("osq show {id}"),
    )
}
