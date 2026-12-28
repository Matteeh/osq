//! Proves a running task's lock holds the archive until the run ends.

#[allow(
    dead_code,
    reason = "this target uses only the shared helpers it needs"
)]
mod support;

use std::fs;
use std::path::Path;

use osq_core::event::DoneData;
use osq_core::{Envelope, Event, Feature, Reaction};
use osq_feature_archive::ArchiveFeature;

use support::{scratch, tree};

/// The fixture change folder relative to a project root.
const CHANGE: &str = "openspec/changes/007-sample";

/// The archived folder relative to a project root.
const ARCHIVED: &str = "openspec/changes/archive/007-sample";

/// The fixed time the test event carries.
const AT: &str = "2026-10-21T08:10:00.000Z";

/// Proves a running task's lock holds the archive until the run ends.
///
/// Covers: rust-archive/running-lock-holds-the-archive
#[test]
fn running_lock_holds_the_archive() {
    let root = scratch("reaction-running-lock");
    let change = root.join(CHANGE);
    write(
        &change.join(".run/running/2.pid"),
        "{\"pid\":4243,\"startedAt\":1793872800000}",
    );
    write(
        &change.join(".run/running/1.process.json"),
        "{\"pid\":4243,\"pgid\":4243,\"startTicks\":1}",
    );
    let envelope = done("2", AT);
    let before = tree(&root);

    for _ in 0..2 {
        let error = ArchiveFeature
            .react(&Reaction::new(&root, &change, &envelope))
            .expect_err("the running lock holds the archive");
        assert_eq!(
            error.to_string(),
            "archive failed: 007-sample waits for the run of task 2 to end"
        );
        assert_eq!(tree(&root), before, "a waiting reaction writes nothing");
    }

    fs::remove_file(change.join(".run/running/2.pid")).expect("the lock is removed");

    let output = ArchiveFeature
        .react(&Reaction::new(&root, &change, &envelope))
        .expect("the change archives once the lock is gone");

    assert_eq!(output.text, "");
    assert!(root.join(ARCHIVED).is_dir(), "the change archives");
    assert!(!change.exists(), "the active change folder is gone");
}

/// Builds a `done` event for one task.
fn done(task: &str, at: &str) -> Envelope {
    Envelope {
        timestamp: at.to_owned(),
        event: Event::Done(DoneData {
            task: task.to_owned(),
        }),
    }
}

/// Writes one file under the scratch root, creating its folders.
fn write(path: &Path, contents: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("the file's folders are created");
    }
    fs::write(path, contents).expect("the file is written");
}
