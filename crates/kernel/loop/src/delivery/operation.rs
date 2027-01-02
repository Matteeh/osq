//! The one operation entry point and the delivery it ends with.
//!
//! An operation runs through the first feature that lists it. Delivery runs
//! afterwards unless the operation only reads, as ADR 030 and ADR 034 say.

use osq_core::{Access, Call, Feature, FeatureError, Operation, Reply};

use osq_kernel_storage::check_state;

use super::failure::ReactionFailure;
use super::run::{DeliveryReport, deliver};

/// What one operation through the loop gave: its result and delivery's reports.
///
/// Implements: rust-loop/operation-entry-point
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OperationRun {
    /// What the operation itself gave.
    pub result: Result<Reply, FeatureError>,
    /// Delivery failures, in the order they happened.
    pub failures: Vec<ReactionFailure>,
    /// Delivery warnings, in the order they happened.
    pub warnings: Vec<String>,
}

/// Runs one operation through its feature, then delivers new events unless it
/// only reads.
///
/// Implements: rust-loop/operation-entry-point
#[must_use]
pub fn run_operation(features: &[Box<dyn Feature>], call: &Call) -> OperationRun {
    let Some((feature, operation)) = listed(features, &call.operation) else {
        return OperationRun {
            result: Err(FeatureError::unknown_operation(call.operation.clone())),
            failures: Vec::new(),
            warnings: Vec::new(),
        };
    };
    if let Err(error) = check_state(&call.root) {
        return OperationRun {
            result: Err(FeatureError::failed(
                call.operation.clone(),
                error.to_string(),
            )),
            failures: Vec::new(),
            warnings: Vec::new(),
        };
    }
    let result = feature.call(call);
    let delivers = match operation.access {
        Access::Read => false,
        Access::Plan | Access::Human | Access::Local => true,
    };
    let report = if delivers {
        deliver(features, &call.root)
    } else {
        DeliveryReport::default()
    };
    OperationRun {
        result,
        failures: report.failures,
        warnings: report.warnings,
    }
}

/// The first feature that lists a named operation, with that operation.
///
/// Implements: rust-loop/operation-entry-point
fn listed<'a>(
    features: &'a [Box<dyn Feature>],
    name: &str,
) -> Option<(&'a dyn Feature, Operation)> {
    features.iter().find_map(|feature| {
        feature
            .operations()
            .into_iter()
            .find(|operation| operation.name == name)
            .map(|operation| (feature.as_ref(), operation))
    })
}
