//! Proves a change whose `.run/events` cannot be listed is an error.

use std::fs;
use std::path::{Path, PathBuf};

use osq_kernel_storage::{ChangeEntry, Location, StorageError, read_change};

/// A fresh temporary project root, with anything at that name removed.
fn temp_root(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("unlisted_events")
        .join(name);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("create the scratch root");
    root
}

/// An entry for the active change folder of a scratch root.
fn entry(root: &Path, folder: &str) -> ChangeEntry {
    ChangeEntry {
        folder: folder.to_owned(),
        location: Location::Active,
        path: root.join("openspec").join("changes").join(folder),
    }
}

/// Proves a missing `.run/events` reads, while a file in its place is an error.
///
/// Covers: rust-storage/events-that-cannot-be-listed
#[test]
fn events_that_cannot_be_listed() {
    let root = temp_root("events_that_cannot_be_listed");
    let change = entry(&root, "001-x");
    fs::create_dir_all(&change.path).expect("create the change folder");

    let snapshot = read_change(&change).expect("a change without events reads");
    assert!(snapshot.facts.is_none());

    let events = change.path.join(".run").join("events");
    fs::create_dir_all(events.parent().expect("the events folder has a parent"))
        .expect("create the run folder");
    fs::write(&events, "not a folder").expect("write a file in the events folder's place");

    let error = read_change(&change).expect_err("an unlisted events folder is an error");
    let StorageError::Read { path, .. } = error else {
        panic!("expected a read error, got {error:?}");
    };
    assert_eq!(path, events);
}
