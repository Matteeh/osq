//! Harnesses adapter: starts one harness tool per role and translates its stream into events.
//!
//! A kernel crate depends only on core and other kernel crates (ADR 022).

mod claude;
mod json;
mod launch;
mod named;
mod opencode;
mod pi;
mod process;
mod strays;
mod verify;

pub use claude::{
    ClaudeHarness, ClaudeStreamState, claude_args, claude_line_events, resolve_claude_binary,
};
pub use named::named_harness;
pub use opencode::{
    OpencodeHarness, OpencodeSettings, OpencodeStreamState, opencode_args, opencode_line_events,
    opencode_session_remainder, resolve_opencode_binary,
};
pub use pi::{
    PiHarness, PiPreflight, PiPreflightError, PiReady, PiSettings, PiStreamState,
    PiVersionAssessment, PiVersionRange, assess_pi_version, pi_args, pi_line_events, preflight_pi,
    resolve_pi_binary,
};
pub use process::{
    FollowLimits, GroupStop, ProcessError, ProcessFiles, ProcessOutcome, ProcessRecord,
    ProcessSpec, ProcessWatch, follow_process, process_record_alive, read_process_record,
    run_process, run_process_detached, run_process_until, run_process_watched, stop_process_group,
};
pub use strays::{
    ProcessEntry, ProcessTable, Stray, StrayCheck, StrayRules, find_strays, read_processes,
    stray_check,
};
pub use verify::{VerifyOutcome, VerifyRequest, run_verify, run_verify_recorded};
