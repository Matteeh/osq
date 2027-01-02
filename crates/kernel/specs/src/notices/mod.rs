//! Notices about what to look at in a change's plan before approval.

mod capability;
mod departures;
mod facts;
mod review;
mod rules;

use osq_core::NoticeLimits;
use std::path::Path;

pub use capability::{
    creates_capability, declared_creates, living_capabilities, resembling_capability,
};
pub use departures::{AdrDeparture, adr_departures};
pub use facts::{is_frozen_test, resolved_scope};
pub use review::{PlanReview, ReviewLevel, read_plan_review};

/// How serious a notice is: red, amber or grey.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoticeSeverity {
    /// Something that blocks a safe approval.
    Red,
    /// Something worth a look before approving.
    Amber,
    /// Something to know, not a reason to pause.
    Grey,
}

impl NoticeSeverity {
    /// The lowercase severity word.
    ///
    /// Implements: rust-specs/approval-notices
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Red => "red",
            Self::Amber => "amber",
            Self::Grey => "grey",
        }
    }
}

/// One thing to look at in a change's plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    /// The rule's stable id.
    pub id: &'static str,
    /// How serious the notice is.
    pub severity: NoticeSeverity,
    /// The short heading of the notice.
    pub label: String,
    /// What the notice names.
    pub detail: String,
}

/// A change's notices in display order and how many lead.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notices {
    /// The notices, in rule order.
    pub items: Vec<Notice>,
    /// How many notices print before the rest fold.
    pub max_shown: usize,
}

impl Notices {
    /// Whether any notice is red or amber.
    ///
    /// Implements: rust-specs/approval-notices
    #[must_use]
    pub fn unusual(&self) -> bool {
        self.items
            .iter()
            .any(|notice| matches!(notice.severity, NoticeSeverity::Red | NoticeSeverity::Amber))
    }

    /// The lines a command prints for these notices.
    ///
    /// Implements: rust-specs/notice-lines
    #[must_use]
    pub fn lines(&self) -> Vec<String> {
        if self.items.is_empty() {
            return Vec::new();
        }
        let heading = if self.unusual() {
            "Notices:"
        } else {
            "Notices: Nothing unusual"
        };
        let mut lines = vec![heading.to_owned()];
        for notice in self.items.iter().take(self.max_shown) {
            lines.push(format!(
                "  {} {} \u{2014} {}",
                notice.severity.as_str().to_uppercase(),
                notice.label,
                notice.detail
            ));
        }
        let folded: Vec<&Notice> = self.items.iter().skip(self.max_shown).collect();
        if !folded.is_empty() {
            let labels = folded
                .iter()
                .map(|notice| notice.label.as_str())
                .collect::<Vec<_>>()
                .join(", ");
            lines.push(format!("  {} more: {labels}", folded.len()));
        }
        lines
    }
}

/// Reads what to look at in one change folder before it is approved.
///
/// Implements: rust-specs/approval-notices
#[must_use]
pub fn read_notices(project_root: &Path, folder: &Path, limits: &NoticeLimits) -> Notices {
    let facts = facts::read(project_root, folder);
    let living = living_capabilities(project_root);
    let items = rules::items(&facts, &living, limits);
    Notices {
        items,
        max_shown: limits.max_shown,
    }
}
