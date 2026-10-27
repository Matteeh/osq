//! The land findings: a proposal's `land` value that is not a mode, and its
//! `try` key while the land mode is auto.

use osq_core::LandMode;
use osq_kernel_config::Config;
use osq_kernel_specs::{LandField, ProposalLand};

use super::finding::{Finding, Severity};

/// The error for a proposal whose `land` value is not a mode.
const INVALID_LAND: &str = "proposal.md's land must be auto or manual";
/// The error for a `try` key on a change whose land mode is auto.
const TRY_ON_AUTO: &str = "proposal.md sets try while land is auto; set land: manual or remove try";

/// The land findings for one proposal, after the proposal rules' findings.
///
/// Implements: rust-lint/lint-land-mode
pub(crate) fn findings(land: &ProposalLand, config: &Config, file: &str) -> Vec<Finding> {
    let mode = match land.land {
        LandField::Invalid => {
            return vec![Finding::new(Severity::Error, file, None, INVALID_LAND)];
        }
        LandField::Mode(mode) => mode,
        LandField::Absent => config.land.default,
    };
    if land.try_text.is_some() && mode == LandMode::Auto {
        return vec![Finding::new(Severity::Error, file, None, TRY_ON_AUTO)];
    }
    Vec::new()
}
