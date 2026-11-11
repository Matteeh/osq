//! Proves delivery ends for a change whose folder a reaction moved away.

mod delivery_support;

use std::fs;
use std::sync::{Arc, Mutex};

use delivery_support::{
    Call, TestFeature, active_change, folder_name, rejected, scratch, write_events,
};
use osq_core::{Command, EventKind, Feature, FeatureError, Invocation, Output, Reaction};
use osq_kernel_loop::run_command;

/// A feature that moves `001-a` into the archive when it reacts.
#[derive(Clone)]
struct Mover {
    /// Whether the move ends with a failed reaction.
    fail: bool,
    /// The change folders `react` was called for, in order.
    calls: Arc<Mutex<Vec<String>>>,
}

impl Mover {
    /// Builds a mover that fails after moving when `fail` is set.
    fn new(fail: bool) -> Self {
        Self {
            fail,
            calls: Arc::new(Mutex::new(Vec::new())),
        }
    }

    /// The change folders `react` was called for so far.
    fn recorded(&self) -> Vec<String> {
        self.calls.lock().expect("the call log is readable").clone()
    }
}

impl Feature for Mover {
    /// The feature's name.
    fn name(&self) -> &'static str {
        "mover"
    }

    /// The commands the feature lists.
    fn commands(&self) -> Vec<Command> {
        Vec::new()
    }

    /// Runs a command the mover does not offer.
    fn run(&self, invocation: &Invocation) -> Result<Output, FeatureError> {
        Err(FeatureError::unknown_command(invocation.command.clone()))
    }

    /// The event kinds the feature reacts to.
    fn reacts_to(&self) -> Vec<EventKind> {
        vec![EventKind::Rejected]
    }

    /// Moves `001-a` into the archive, then gives the row's result.
    fn react(&self, reaction: &Reaction<'_>) -> Result<Output, FeatureError> {
        let folder = folder_name(reaction.change);
        self.calls
            .lock()
            .expect("the call log is writable")
            .push(folder.clone());
        if folder == "001-a" {
            let archive = reaction
                .root
                .join("openspec")
                .join("changes")
                .join("archive");
            fs::create_dir_all(&archive).expect("the archive folder is created");
            fs::rename(reaction.change, archive.join(&folder)).expect("the change folder is moved");
            if self.fail {
                return Err(FeatureError::failed("mover", "no"));
            }
        }
        Ok(Output::text(""))
    }
}

/// Proves both rows of the reaction-moves-the-change table.
///
/// Covers: rust-loop/reaction-moves-the-change
#[test]
fn reaction_moves_the_change() {
    moved_row("ok", false);
    moved_row("err", true);
}

/// Runs delivery for one row and checks the folder and its reports.
fn moved_row(row: &str, fail: bool) {
    let root = scratch("delivery_moved", row);
    let one = active_change(&root, "001-a");
    write_events(&one, "change.jsonl", &[rejected("1"), rejected("2")]);
    let two = active_change(&root, "002-b");
    write_events(&two, "change.jsonl", &[rejected("3")]);

    let mover = Mover::new(fail);
    let seen = TestFeature::new("seen").kinds(&[EventKind::Rejected]);
    let features: Vec<Box<dyn Feature>> = vec![Box::new(mover.clone()), Box::new(seen.clone())];
    let run = run_command(&features, &Invocation::new(&root, "noop", Vec::new()));

    assert_eq!(mover.recorded(), ["001-a", "002-b"]);
    assert_eq!(seen_changes(&seen), ["002-b"]);
    assert_eq!(run.warnings, Vec::<String>::new());
    assert!(!root.join("openspec").join("changes").join("001-a").exists());
    let archived = root
        .join("openspec")
        .join("changes")
        .join("archive")
        .join("001-a");
    assert!(archived.is_dir());
    assert!(!archived.join(".run").join("delivered").exists());
    if fail {
        assert_eq!(run.failures.len(), 1);
        let failure = &run.failures[0];
        assert_eq!(failure.feature, "mover");
        assert_eq!(failure.event, "rejected");
        assert_eq!(failure.change, "001-a");
        assert_eq!(failure.message, "mover failed: no");
    } else {
        assert_eq!(run.failures.len(), 0);
    }
}

/// The change folders the `seen` feature reacted to, in order.
fn seen_changes(seen: &TestFeature) -> Vec<String> {
    seen.recorded()
        .into_iter()
        .filter_map(|call| match call {
            Call::React { change, .. } => Some(change),
            Call::Run(_) => None,
        })
        .collect()
}
