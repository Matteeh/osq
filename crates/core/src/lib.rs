//! osq core: the types, state machines and traits every other crate builds on.
//!
//! Core does no IO and depends on nothing else in the workspace (ADR 022).

pub mod change;
pub mod change_id;
pub mod command;
pub mod event;
pub mod feature;
pub mod fold;
pub mod graph;
pub mod land;
pub mod language;
pub mod managed;
pub mod notice;
pub mod operation;
pub mod schedule;
pub mod scope;
pub mod seal;
pub mod stack_circle;
pub mod stack_cut;
pub mod tool;

pub use change::{ApproveError, Approved, ArchiveError, Archived, Change, Draft};
pub use change_id::{ChangeId, ChangeIdError, ChangeNotFound, parse_change_id};
pub use command::{CommandArgument, CommandGroup, CommandOption};
pub use event::{Envelope, Event, EventError, EventKind, event_line, parse_event_line};
pub use feature::{Command, Feature, FeatureError, Invocation, Output, Printed, Reaction};
pub use fold::{
    ChangeRecord, ChangeState, ChangeStatus, Stream, TaskId, TaskState, TaskStatus, apply,
    apply_change, apply_task, change_status,
};
pub use graph::{Edge, EdgeKind, Finding, Graph, Location, Node, NodeId, Rule, run_rules, tag_id};
pub use land::{LandCandidate, LandMode, land_next};
pub use language::{Language, language_of};
pub use managed::{
    AGENTS_BLOCK, CLAUDE_PLAN_COMMAND, GITATTRIBUTES_BLOCK, PLANNER_BLOCK, TraceabilityFile,
    apply_gitattributes_block, apply_rules_block, apply_traceability_block, managed_file,
    replace_managed_block, traceability_block,
};
pub use notice::NoticeLimits;
pub use operation::{Access, Call, Operation, OperationInput, Reply};
pub use schedule::{
    Dependency, QueuedChange, RunningChange, Schedule, ScheduleState, ScheduledChange, lock_unit,
    schedule,
};
pub use scope::{
    ChangedPath, DisallowReason, Disallowed, LockRule, PathChange, ScopeAudit, audit_scope,
    scope_covers_path,
};
pub use seal::{ComputedSeal, Seal, SealError, compute_seal};
pub use stack_circle::{StackCircle, stack_circles};
pub use stack_cut::{
    DependencyState, StackCut, StackedOnLine, decide_stack_cut, parse_stacked_on,
    stack_archive_checks,
};
pub use tool::{CommandTool, ToolInput};
