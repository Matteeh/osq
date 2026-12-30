//! Tests that a file's value is built again only when the file changed.

use osq_kernel_specs::FileMemo;
use std::cell::Cell;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

/// How long a test waits so the memo trusts a file's change time.
const SETTLE: Duration = Duration::from_millis(2100);

/// A fresh folder under the test target's temporary directory.
fn scratch(name: &str) -> PathBuf {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("remembered-files")
        .join(name);
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).expect("a scratch folder");
    directory
}

/// Proves "A file read again".
///
/// Covers: rust-specs/a-file-read-again
#[test]
fn a_file_read_again() {
    let directory = scratch("read-again");
    let path = directory.join("value.txt");
    let memo = FileMemo::new();
    let calls = Cell::new(0);
    let build = |text: &str| {
        calls.set(calls.get() + 1);
        text.to_owned()
    };

    fs::write(&path, "one").expect("write the file");
    thread::sleep(SETTLE);

    assert_eq!(memo.read(&path, &build).expect("first read"), "one");
    assert_eq!(memo.read(&path, &build).expect("second read"), "one");
    assert_eq!(calls.get(), 1, "the unchanged file is built once");

    fs::write(&path, "two").expect("write the file again");
    assert_eq!(memo.read(&path, &build).expect("changed read"), "two");
    assert_eq!(calls.get(), 2, "the changed file is built again");

    fs::remove_file(&path).expect("remove the file");
    let error = memo
        .read(&path, &build)
        .expect_err("the removed file fails");
    assert_eq!(error.kind(), ErrorKind::NotFound);
    assert_eq!(calls.get(), 2, "an unreadable file builds nothing");
}

/// Proves "Two quick writes".
///
/// Covers: rust-specs/two-quick-writes
#[test]
fn two_quick_writes() {
    let directory = scratch("quick-writes");
    let path = directory.join("value.txt");
    let memo = FileMemo::new();
    let build = |text: &str| text.to_owned();

    for index in 0..200 {
        let first = format!("a{index:03}");
        let second = format!("b{index:03}");

        fs::write(&path, &first).expect("write the first text");
        assert_eq!(
            memo.read(&path, &build).expect("read the first text"),
            first
        );

        fs::write(&path, &second).expect("write the second text");
        assert_eq!(
            memo.read(&path, &build).expect("read the second text"),
            second
        );
    }
}
