//! TypeScript's `osq show --json` document.

mod digest;
mod document;
mod event;
mod land;
mod planning;
mod tasks;
mod value;
mod verification;

pub(crate) use document::{location, task_status};
pub(crate) use value::{Value, render};

use crate::archived::{Row, View};
use crate::facts::LandFacts;
use crate::model::Change;

/// One change's JSON text, without the final newline.
pub(crate) fn format(change: &Change, land: Option<&LandFacts>) -> String {
    document::build(change, land)
}

/// One archived change's land view as show --json prints it.
pub(crate) fn land_value(view: &View) -> Value {
    land::value(view)
}

/// One recertification row as show --json prints it.
pub(crate) fn recertification_value(row: &Row) -> Value {
    planning::recertification(row)
}

/// The digest object of a change as show --json prints it.
pub(crate) fn digest_value(change: &Change) -> Value {
    digest::value(change)
}
