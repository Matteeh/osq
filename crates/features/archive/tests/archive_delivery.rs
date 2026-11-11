//! Proves delivery archives a finished change through a command and a pass.

#[allow(
    dead_code,
    reason = "this target uses only the shared helpers it needs"
)]
mod support;

use std::fs;
use std::path::Path;

use osq_core::{Command, Feature, FeatureError, Invocation, Output};
use osq_feature_archive::ArchiveFeature;
use osq_kernel_loop::{CommandRun, LaneMode, Loop, LoopSetup, PassReport, run_command};
use osq_kernel_storage::timestamp_ms;

use support::{scratch, tree};

/// The fixture change every scratch copy holds.
const CHANGE: &str = "openspec/changes/007-sample";

/// The archived folder relative to a project root.
const ARCHIVED: &str = "openspec/changes/archive/007-sample";

/// The fixed time the loop's pass runs at.
const AT: &str = "2026-11-04T10:00:00.000Z";

/// A feature that lists `noop` and writes nothing.
struct NoopFeature;

impl Feature for NoopFeature {
    /// The feature's name.
    fn name(&self) -> &'static str {
        "noop"
    }

    /// The feature's one command.
    fn commands(&self) -> Vec<Command> {
        vec![Command::new("noop", "does nothing", "")]
    }

    /// Gives empty output.
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        let _ = invocation;
        Ok(Output::text(""))
    }
}

/// Proves a command's delivery archives a change whose tasks are all done.
///
/// Covers: rust-archive/command-delivers-the-last-done
#[test]
fn command_delivers_the_last_done() {
    let root = scratch("delivery-last-done");

    let run = command(&root);

    assert_eq!(run.result, Ok(Output::text("")));
    assert_eq!(run.failures, Vec::new());
    assert_eq!(run.warnings, Vec::<String>::new());
    assert!(root.join(ARCHIVED).is_dir(), "the change archives");
    assert!(!root.join(CHANGE).exists(), "the change folder is gone");
}

/// Proves a failed archive is reported once per event and then remembered.
///
/// Covers: rust-archive/command-reports-a-failed-archive-once-per-event
#[test]
fn command_reports_a_failed_archive_once_per_event() {
    let root = scratch("delivery-failed-once");
    append(&root.join(CHANGE).join("proposal.md"), "More.");
    let expected = "archive could not handle done for 007-sample: archive failed: 007-sample changed since it was approved";

    let first = command(&root);
    assert_eq!(failures(&first), [expected]);
    let second = command(&root);
    assert_eq!(failures(&second), [expected]);
    let third = command(&root);
    assert_eq!(failures(&third), Vec::<String>::new());
    let before = tree(&root);

    let fourth = command(&root);

    assert_eq!(failures(&fourth), Vec::<String>::new());
    assert_eq!(tree(&root), before, "the fourth run changes no file");
}

/// Proves a loop pass archives a finished change and a later pass writes nothing.
///
/// Covers: rust-archive/pass-archives-a-finished-change
#[test]
fn pass_archives_a_finished_change() {
    let root = scratch("delivery-pass");
    let now = timestamp_ms(AT).expect("the test time is fixed-form");
    let mut loop_ = Loop::new(LoopSetup {
        root: root.clone(),
        registry: archive_registry,
        lane_mode: LaneMode::OneTask,
    });

    let first = loop_.pass(now).expect("the first pass runs");
    assert_eq!(first.started, Vec::<String>::new());
    assert_eq!(first.failures, Vec::new());
    assert_eq!(first.warnings, Vec::<String>::new());
    assert!(root.join(ARCHIVED).is_dir(), "the change archives");
    assert!(!root.join(CHANGE).exists(), "the change folder is gone");
    let before = tree(&root.join("openspec"));

    let second: PassReport = loop_.pass(now).expect("the second pass runs");

    assert_eq!(second.failures, Vec::new());
    assert_eq!(second.warnings, Vec::<String>::new());
    assert_eq!(
        tree(&root.join("openspec")),
        before,
        "the second pass changes no file"
    );
}

/// Runs `noop` with the archive and noop features at one root.
fn command(root: &Path) -> CommandRun {
    let features: Vec<Box<dyn Feature>> = vec![Box::new(ArchiveFeature), Box::new(NoopFeature)];
    run_command(&features, &Invocation::new(root, "noop", Vec::new()))
}

/// The displayed failures of one command run.
fn failures(run: &CommandRun) -> Vec<String> {
    run.failures.iter().map(ToString::to_string).collect()
}

/// The registry of a pass that gives only the archive feature.
fn archive_registry() -> Vec<Box<dyn Feature>> {
    vec![Box::new(ArchiveFeature)]
}

/// Appends text to one file.
fn append(path: &Path, text: &str) {
    let current = fs::read_to_string(path).expect("the file reads");
    fs::write(path, format!("{current}{text}")).expect("the file is written");
}
