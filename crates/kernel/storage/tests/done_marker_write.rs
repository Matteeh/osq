//! Proves writing the done marker a passing task leaves.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use osq_kernel_storage::{read_done_scope, task_scope_hash, write_done_marker};

/// The fixed time the written marker records.
const NOW: &str = "2026-01-01T00:00:00.000Z";

/// A fresh temporary folder for one test row, with nothing left at its name.
fn temp_folder(test: &str, name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(test).join(name);
    let _ = fs::remove_dir_all(&folder);
    folder
}

/// Writes a file, creating its parent folders.
fn write(path: &Path, text: &str) {
    fs::create_dir_all(
        path.parent()
            .expect("get the fixture file's parent directory"),
    )
    .expect("create the fixture file's parent directory");
    fs::write(path, text).expect("write the fixture file");
}

/// Proves the written marker holds the scope and reads back.
///
/// Covers: rust-storage/written-marker-reads-back
#[test]
fn written_marker_reads_back() {
    let scratch = temp_folder("done_marker_write", "reads-back");
    write(&scratch.join("a.txt"), "a\n");
    let current = task_scope_hash(&scratch, &["a.txt".to_owned(), "gone.txt".to_owned()]);
    let change = scratch.join("change");
    write_done_marker(&change, "1", &current, NOW).expect("the marker writes");
    let text = fs::read_to_string(change.join(".run/done/1")).expect("the marker reads");
    let a_hash = current
        .files
        .iter()
        .find(|file| file.path == "a.txt")
        .and_then(|file| file.hash.clone())
        .expect("a.txt has a hash");
    let expected = format!(
        "---\nscope_resolver: 2\nscope_hash: {}\nexit_code: 0\nscope_files:\n  a.txt: {a_hash}\n  gone.txt: null\n---\n{NOW}\n",
        current.hash
    );
    assert_eq!(text, expected, "the marker's text");
    let scope = read_done_scope(&change, "1").expect("the marker's scope reads");
    assert_eq!(scope.scope_hash, current.hash, "the recorded scope hash");
    assert_eq!(
        scope.scope_files,
        BTreeMap::from([
            (String::from("a.txt"), Some(a_hash)),
            (String::from("gone.txt"), None),
        ]),
        "the recorded scope files"
    );
}

/// One row of a marker that cannot be written.
struct BadRow {
    /// The row's folder name.
    name: &'static str,
    /// Whether the change folder itself is a file or the task path is a folder.
    change_is_file: bool,
}

/// Proves a marker that cannot be written names the path and the io error.
///
/// Covers: rust-storage/written-marker-reads-back
#[test]
fn marker_that_cannot_be_written_names_the_path() {
    let rows = [
        BadRow {
            name: "change-is-file",
            change_is_file: true,
        },
        BadRow {
            name: "task-is-folder",
            change_is_file: false,
        },
    ];
    for row in rows {
        let scratch = temp_folder("done_marker_write", row.name);
        let change = scratch.join("change");
        let path = if row.change_is_file {
            write(&change, "not a folder\n");
            change.join(".run").join("done").join("1")
        } else {
            fs::create_dir_all(change.join(".run/done/1")).unwrap();
            change.join(".run").join("done").join("1")
        };
        let current = task_scope_hash(&scratch, &[]);
        let error = write_done_marker(&change, "1", &current, NOW)
            .expect_err("the marker cannot be written");
        let display = error.to_string();
        assert!(
            display.starts_with(&format!("cannot write {}: ", path.display())),
            "{}: {display:?}",
            row.name
        );
    }
}
