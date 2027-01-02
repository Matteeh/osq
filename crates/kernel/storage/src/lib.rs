//! Storage adapter: reads the committed files and builds the typed read model, cached in an index that can be rebuilt.
//!
//! A kernel crate depends only on core and other kernel crates (ADR 022).

mod files;

pub mod model;
pub mod plan_files;
pub mod query;
pub mod read;
pub mod scope;
pub mod state;
pub mod write;

pub use files::{
    BackupRule, back_up_state, backup_folder, check_state, day_of, folder_of_state,
    is_state_in_database, state_in_database, state_wake_folder,
};
pub use model::{
    TaskOutcome, TrialLabels, build_read_model, read_trial_labels, replace_read_model,
    task_outcomes, write_read_model, write_task_outcomes,
};
pub use plan_files::{
    PlanFileError, awaits_approval, delete_plan_file, list_plan_files, read_plan_file,
    read_plan_files, replace_plan_files, write_plan_file,
};
pub use query::tables::{HISTORY_TABLES, HistoryTable};
pub use query::{HistoryQueryError, HistoryRows, HistoryValue, query_history};
pub use read::{
    AfterLandFailure, ArchivedEvents, AutopilotMarker, AutopilotStop, CapabilityDelta,
    CapabilitySidecars, ChangeEntry, ChangeFiles, ChangeLookupError, ChangeSnapshot, ChangeTimes,
    ChangeTree, DeadAttempt, DependencyPair, DoneMarker, EventFacts, HaltMarker, ItemApproval,
    LandFacts, LandTask, LinkEntry, Location, LockFile, ManifestNotices, ManualEdit, Notice,
    NowFacts, NowTask, PauseRecord, PlanRecord, PlanRunRecord, PlanningEnd, PlanningSession,
    PreSpawnHistory, QueueApproval, QueueApprovalEntry, QueueEntry, QueueTitle, Rejection,
    ResultSections, RetryContext, RetryGroup, RunningLock, ScopeHistory, ScopeResolver,
    ServerRecord, ServiceRecord, Speaker, StartCount, StepTimes, StorageError, StreamActivity,
    TableEvent, TalkMessage, TaskDisclosure, TaskEventFile, TaskFile, TaskHistory, TaskMarkers,
    TaskOutcomeFacts, TaskSize, TaskStop, TokenUse, TreeCandidate, ValidationRun, ValidatorFailing,
    WatchState, WatcherMode, WatcherRecord, archive_tried, change_folder_seal, change_trees,
    changes_named, find_change, frontmatter_string, goal_section, item_approval, list_changes,
    list_tree_changes, markdown_body, parse_result_sections, planning_token_models,
    read_after_land_failure, read_archive, read_archived_events, read_autopilot_marker,
    read_autopilot_stop, read_capability_sidecars, read_change, read_change_files,
    read_change_fixes, read_change_times, read_dead_output, read_dependencies_added, read_history,
    read_land_facts, read_latest_validation, read_manual_edits, read_measured_ms, read_now_facts,
    read_plan_run, read_plan_run_record, read_planner, read_planner_talk, read_planning_sessions,
    read_queue_approval, read_queue_entries, read_queue_titles, read_recorded_pids, read_rejection,
    read_rejection_planner, read_result_disclosures, read_retry_context, read_running_lock,
    read_server_record, read_stack_circles, read_step_times, read_stream_activity,
    read_task_event_files, read_task_history, read_task_sizes, read_usage_pause, read_watch_state,
    remove_autopilot_stop, timestamp_ms, timestamp_text, validator_failing, watch_state_dir,
    write_autopilot_marker, write_autopilot_stop, write_plan_run, write_queue_approval,
};
pub use scope::{
    DoneMarkerError, DoneScope, RefreshDoneMarkerError, ScopeFile, ScopeHash,
    differing_scope_paths, read_done_scope, refresh_done_marker, task_scope_hash,
    write_done_marker,
};
pub use state::{
    ChangeLockFile, ChangeState, CursorError, DeliveryCursor, EventFile, EventStream, ImportCount,
    ImportError, Marker, StateCopy, StateFileError, StateRecord, StateTask, StoredFile, TaskHold,
    TaskHolder, TaskLock, import_state, is_state_bookkeeping, is_state_path, stored_change_files,
    stored_project_files,
};
pub use write::{append_line, write_durable};
