//! Specs adapter: parses, validates and merges living specs, proposals, task files and delta specs.
//!
//! A kernel crate depends only on core and other kernel crates (ADR 022).

mod decisions;
mod document;
mod markdown;
mod memo;
mod merge;
mod notices;
mod owners;
mod read;
mod validate;

pub use decisions::{
    Adr, AppliesTo, DecisionCode, DecisionFinding, DecisionProblems, DecisionRecords,
    project_rules_errors, read_decisions, render_rules_block, validate_decisions,
};
pub use document::{
    ChecklistItem, Frontmatter, LandField, Proposal, ProposalLand, Sidecar, SidecarError,
    SyntaxError, TaskFile, VerifyStarts, parse_frontmatter, parse_proposal, parse_sidecar,
    parse_task_file, parse_task_list, read_proposal_land,
};
pub use markdown::{
    Delta, LivingSpec, Outcome, Rename, RenameSide, Requirement, Scenario, UnpairedRename,
    code_ownership, js_trim, normalize_requirement_name, parse_delta, parse_living_spec,
    parse_requirement, parse_scenario, section,
};
pub use memo::FileMemo;
pub use merge::{
    MergeChangeError, MergeError, MergedSpec, merge_change, merge_delta, merge_living_spec,
};
pub use notices::{
    AdrDeparture, Notice, NoticeSeverity, Notices, PlanReview, ReviewLevel, adr_departures,
    creates_capability, declared_creates, is_frozen_test, living_capabilities, read_notices,
    read_plan_review, resembling_capability, resolved_scope,
};
pub use owners::{
    CapabilityOwnership, owner_capabilities, read_capability_ownership, scope_covers_path,
    scope_files,
};
pub use read::{
    SpecsError, read_delta, read_living_spec, read_proposal, read_sidecar, read_task_file,
    read_task_list,
};
pub use validate::{
    FindingCode, SpecFinding, check_delta_targets, validate_change, validate_delta,
    validate_living_spec, validate_living_specs, validate_merged_change,
};
