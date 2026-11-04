//! Proves appending one whole line to an event log or record file.

use std::collections::BTreeSet;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::thread;

use osq_kernel_storage::append_line;

/// The threads the concurrent test runs.
const THREADS: usize = 8;

/// The appends each thread makes.
const CALLS: usize = 200;

/// The length in bytes of every line the concurrent test writes.
const LINE_BYTES: usize = 1000;

/// A fresh folder for one row under the target's temp directory.
fn fresh_folder(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("line_append")
        .join(name);
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("create the fixture folder");
    folder
}

/// One row of the "Appending lines" table.
struct Row {
    /// The row's folder name.
    name: &'static str,
    /// The file's text before the call, or none for a missing file.
    before: Option<&'static str>,
    /// Whether the file sits in a folder that does not exist.
    missing_folder: bool,
    /// The line the call appends.
    line: &'static str,
    /// The error kind the call returns, or none when it succeeds.
    kind: Option<ErrorKind>,
    /// The file's text after the call, or none when it stays missing.
    after: Option<&'static str>,
}

/// Every row of the "Appending lines" table.
const ROWS: [Row; 4] = [
    Row {
        name: "new-file",
        before: None,
        missing_folder: false,
        line: "a",
        kind: None,
        after: Some("a\n"),
    },
    Row {
        name: "existing-file",
        before: Some("x\n"),
        missing_folder: false,
        line: "a",
        kind: None,
        after: Some("x\na\n"),
    },
    Row {
        name: "missing-folder",
        before: None,
        missing_folder: true,
        line: "a",
        kind: Some(ErrorKind::NotFound),
        after: None,
    },
    Row {
        name: "newline-line",
        before: Some("x\n"),
        missing_folder: false,
        line: "a\nb",
        kind: Some(ErrorKind::InvalidInput),
        after: Some("x\n"),
    },
];

/// Proves every row of "Appending lines".
///
/// Covers: rust-storage/appending-lines
#[test]
fn appending_lines() {
    for row in &ROWS {
        let folder = fresh_folder(row.name);
        let path = if row.missing_folder {
            folder.join("missing").join("log")
        } else {
            folder.join("log")
        };
        if let Some(before) = row.before {
            fs::write(&path, before).expect("write the file before the call");
        }
        let result = append_line(&path, row.line);
        match row.kind {
            Some(kind) => {
                let error = result.expect_err("the call fails");
                assert_eq!(error.kind(), kind, "{}", row.name);
            }
            None => result.expect("the call succeeds"),
        }
        match row.after {
            Some(after) => assert_eq!(
                fs::read_to_string(&path).expect("read the file after the call"),
                after,
                "{}",
                row.name
            ),
            None => assert!(!path.exists(), "{}: the file stays missing", row.name),
        }
    }
}

/// The line one thread writes on one call, padded with `x` to `LINE_BYTES`.
fn padded_line(thread: usize, call: usize) -> String {
    let mut line = format!("{thread}-{call}-");
    line.push_str(&"x".repeat(LINE_BYTES - line.len()));
    line
}

/// Proves concurrent appends keep every line whole and written once.
///
/// Covers: rust-storage/concurrent-appends-keep-lines-whole
#[test]
fn concurrent_appends_keep_lines_whole() {
    let folder = fresh_folder("concurrent");
    let path = folder.join("log");
    let mut expected = BTreeSet::new();
    for thread in 0..THREADS {
        for call in 0..CALLS {
            expected.insert(padded_line(thread, call));
        }
    }
    let shared = &path;
    thread::scope(|scope| {
        for thread in 0..THREADS {
            scope.spawn(move || {
                for call in 0..CALLS {
                    append_line(shared, &padded_line(thread, call)).expect("append the whole line");
                }
            });
        }
    });
    let text = fs::read_to_string(&path).expect("read the log");
    let mut seen = BTreeSet::new();
    for line in text.split_terminator('\n') {
        assert_eq!(line.len(), LINE_BYTES, "line length of {line:?}");
        assert!(seen.insert(line), "duplicate line {line:?}");
    }
    assert_eq!(seen.len(), THREADS * CALLS, "line count");
    let written: BTreeSet<&str> = expected.iter().map(String::as_str).collect();
    assert_eq!(seen, written, "every line written appears exactly once");
}
