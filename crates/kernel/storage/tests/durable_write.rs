//! Proves the durable replacement of a small state file.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use osq_kernel_storage::write_durable;

/// A fresh folder for one row, under the target's temp directory.
fn fresh_folder(row: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("durable_writes")
        .join(row);
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("create the fixture folder");
    folder
}

/// Asserts the row's folder holds no temporary file.
fn assert_no_temporary(folder: &Path) {
    let left: Vec<_> = fs::read_dir(folder)
        .expect("the folder reads")
        .flatten()
        .map(|entry| entry.file_name())
        .filter(|name| name.to_string_lossy().ends_with(".tmp"))
        .collect();
    assert!(left.is_empty(), "left behind {left:?}");
}

/// Proves the rows of the "Durable writes" table.
///
/// Covers: rust-storage/durable-writes
#[test]
fn durable_writes() {
    let folder = fresh_folder("new-file");
    let path = folder.join("cursor");
    assert!(write_durable(&path, b"new\n").is_ok());
    assert_eq!(fs::read(&path).unwrap(), b"new\n");
    assert_no_temporary(&folder);

    let folder = fresh_folder("existing-file");
    let path = folder.join("cursor");
    fs::write(&path, b"old\n").unwrap();
    assert!(write_durable(&path, b"new\n").is_ok());
    assert_eq!(fs::read(&path).unwrap(), b"new\n");
    assert_no_temporary(&folder);

    let folder = fresh_folder("missing-folder");
    let path = folder.join("missing/cursor");
    let error = write_durable(&path, b"new\n").unwrap_err();
    assert_eq!(error.kind(), ErrorKind::NotFound);
    assert!(!folder.join("missing").exists());
    assert_no_temporary(&folder);

    let folder = fresh_folder("folder-target");
    let path = folder.join("cursor");
    fs::create_dir(&path).unwrap();
    assert!(write_durable(&path, b"new\n").is_err());
    assert!(path.is_dir());
    assert_no_temporary(&folder);
}

/// Proves that writers of one file never fail because of each other.
///
/// Covers: rust-storage/two-writers-of-one-file
#[test]
fn two_writers_of_one_file() {
    let folder = fresh_folder("two-writers");
    let path = folder.join("cursor");
    std::thread::scope(|scope| {
        for writer in 0..4 {
            let path = &path;
            scope.spawn(move || {
                for turn in 0..50 {
                    let text = format!("{writer}\n").repeat(100);
                    write_durable(path, text.as_bytes())
                        .unwrap_or_else(|error| panic!("writer {writer}, turn {turn}: {error}"));
                }
            });
        }
    });
    let text = fs::read_to_string(&path).unwrap();
    let first = text.lines().next().unwrap().to_owned();
    assert_eq!(text, format!("{first}\n").repeat(100), "one whole write");
    assert_no_temporary(&folder);
}
