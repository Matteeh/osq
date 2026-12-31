//! Reading a project's change folders, `.run` markers and event files.
//!
//! The files are the truth (ADR 025): every reader folds the event streams
//! with rust-core and reads Markdown only as far as the tables need.
//!
//! Implements: rust-storage/change-listing
//! Implements: rust-storage/change-snapshot
//! Implements: rust-storage/text-fields
//! Implements: rust-storage/event-file-errors
//! Implements: rust-storage/archived-location-wins
//! Implements: rust-storage/archive-replay
//! Implements: rust-storage/table-events
//! Implements: rust-storage/plan-records
//! Implements: rust-storage/planning-token-models
//! Implements: rust-storage/manifest-notices
//! Implements: rust-storage/history-reading
//! Implements: rust-storage/result-sections
//! Implements: rust-storage/result-disclosures
//! Implements: rust-storage/manual-edit-records
//! Implements: rust-storage/delta-capabilities
//! Implements: rust-storage/task-plans
//! Implements: rust-storage/task-stream-outcomes
//! Implements: rust-storage/change-folder-seal
//! Implements: rust-storage/marker-facts
//! Implements: rust-storage/planning-facts
//! Implements: rust-storage/land-facts
//! Implements: rust-storage/change-trees
//! Implements: rust-storage/change-listing-across-trees
//! Implements: rust-storage/usage-pause-record
//! Implements: rust-storage/autopilot-stop-record
//! Implements: rust-storage/autopilot-marker-record
//! Implements: rust-storage/autopilot-stop-writer
//! Implements: rust-storage/after-land-failure-record
//! Implements: rust-storage/queue-item-titles
//! Implements: rust-storage/queue-item-hashes
//! Implements: rust-storage/queue-approval-record
//! Implements: rust-storage/retry-context
//! Implements: rust-storage/dead-marker-output
//! Implements: rust-storage/change-folder-files
//! Implements: rust-storage/now-facts
//! Implements: rust-storage/watch-state-records
//! Implements: rust-storage/server-record
//! Implements: rust-storage/validator-failing-record
//! Implements: rust-storage/archived-events
//! Implements: rust-storage/task-history
//! Implements: rust-storage/rejection-planner
//! Implements: rust-storage/task-sizes
//! Implements: rust-storage/dependencies-added
//! Implements: rust-storage/change-fixes
//! Implements: rust-storage/result-disclosure-reader
//! Implements: rust-storage/latest-validation
//! Implements: rust-storage/task-event-files
//! Implements: rust-storage/capability-sidecars
//! Implements: rust-storage/recorded-osq-pids
//! Implements: rust-storage/plan-run-record
//! Implements: rust-storage/stack-circles
//! Implements: rust-storage/failed-archive-record
//! Implements: rust-storage/change-document-facts
//! Implements: rust-storage/timestamp-text
//! Implements: rust-storage/pause-end
//! Implements: rust-storage/stream-activity
//! Implements: rust-storage/planning-sessions
//! Implements: rust-storage/change-times

mod archived_events;
mod autopilot;
mod change_files;
mod coverage;
mod document;
mod error;
mod fixes;
mod land;
mod listing;
mod lookup;
mod manual;
mod now;
mod pending;
mod plan_run;
mod planner_talk;
mod planning_models;
mod planning_sessions;
mod queue;
mod queue_approval;
mod recorded_pids;
mod rejection;
mod results;
mod retry;
mod seal;
mod sections;
mod snapshot;
mod stack_circles;
mod steps;
mod task_history;
mod text;
mod trees;
mod validation;
mod validator;
mod watch;

pub use archived_events::{ArchivedEvents, read_archived_events};
pub use autopilot::{
    AutopilotMarker, read_autopilot_marker, remove_autopilot_stop, write_autopilot_marker,
    write_autopilot_stop,
};
pub use change_files::{ChangeFiles, DoneMarker, LockFile, read_change_files};
pub use coverage::{
    CapabilitySidecars, TaskEventFile, read_capability_sidecars, read_task_event_files,
};
pub use document::{
    ChangeTimes, Rejection, read_change_times, read_measured_ms, read_planner, read_rejection,
};
pub use error::StorageError;
pub use fixes::read_change_fixes;
pub use land::{LandFacts, LandTask, read_land_facts};
pub use listing::{ChangeEntry, Location, list_changes};
pub use lookup::{ChangeLookupError, changes_named, find_change};
pub use manual::{ManualEdit, read_manual_edits};
pub use now::{NowFacts, NowTask, read_now_facts};
pub use pending::{
    AfterLandFailure, AutopilotStop, PauseRecord, archive_tried, read_after_land_failure,
    read_autopilot_stop, read_usage_pause, watch_state_dir,
};
pub use plan_run::{PlanRunRecord, read_plan_run, read_plan_run_record, write_plan_run};
pub use planner_talk::{Speaker, TalkMessage, read_planner_talk};
pub use planning_models::planning_token_models;
pub use planning_sessions::{PlanningEnd, PlanningSession, read_planning_sessions};
pub use queue::{QueueEntry, QueueTitle, read_queue_entries, read_queue_titles};
pub use queue_approval::{
    ItemApproval, QueueApproval, QueueApprovalEntry, item_approval, read_queue_approval,
    write_queue_approval,
};
pub use recorded_pids::read_recorded_pids;
pub use rejection::read_rejection_planner;
pub use results::{TaskDisclosure, read_result_disclosures};
pub use retry::{RetryContext, read_dead_output, read_retry_context};
pub use seal::change_folder_seal;
pub use sections::{ResultSections, parse_result_sections};
pub use snapshot::{
    CapabilityDelta, ChangeSnapshot, DeadAttempt, EventFacts, HaltMarker, LinkEntry,
    ManifestNotices, Notice, PlanRecord, RunningLock, TableEvent, TaskFile, TaskMarkers,
    TaskOutcomeFacts, read_archive, read_change, read_history, read_running_lock,
};
pub use stack_circles::read_stack_circles;
pub use steps::{StepTimes, TaskStop, read_step_times};
pub use task_history::{
    DependencyPair, PreSpawnHistory, RetryGroup, ScopeHistory, ScopeResolver, StartCount,
    StreamActivity, TaskHistory, TaskSize, TokenUse, read_dependencies_added, read_stream_activity,
    read_task_history, read_task_sizes,
};
pub use text::{frontmatter_string, goal_section, markdown_body, timestamp_ms, timestamp_text};
pub use trees::{ChangeTree, TreeCandidate, change_trees, list_tree_changes};
pub use validation::{ValidationRun, read_latest_validation};
pub use validator::{ValidatorFailing, validator_failing};
pub use watch::{
    ServerRecord, ServiceRecord, WatchState, WatcherMode, WatcherRecord, read_server_record,
    read_watch_state,
};
