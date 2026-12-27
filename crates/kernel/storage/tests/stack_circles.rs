//! Proves reading the stacked approvals that wait for each other from disk,
//! every row of the rust-storage "Circles on disk" scenario.

use std::fs;
use std::path::{Path, PathBuf};

use osq_core::StackCircle;
use osq_kernel_storage::read_stack_circles;

/// A fresh temporary folder for one row, with nothing left at its name.
fn temp_folder(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("stack_circles")
        .join(name);
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("create the fixture folder");
    folder
}

/// The stacked-on file of the stacked approval `folder` under `root`.
fn stacked_on(root: &Path, folder: &str) -> PathBuf {
    root.join(folder)
        .join("openspec")
        .join("changes")
        .join(folder)
        .join(".run")
        .join("stacked-on")
}

/// Writes a stacked approval's `.run/stacked-on` file.
fn write_stacked_on(root: &Path, folder: &str, text: &str) {
    let path = stacked_on(root, folder);
    fs::create_dir_all(path.parent().expect("the stacked-on file has a parent"))
        .expect("create the stacked-on folder");
    fs::write(path, text).expect("write the stacked-on file");
}

/// Writes raw bytes to a stacked approval's `.run/stacked-on` file.
fn write_stacked_on_bytes(root: &Path, folder: &str, bytes: &[u8]) {
    let path = stacked_on(root, folder);
    fs::create_dir_all(path.parent().expect("the stacked-on file has a parent"))
        .expect("create the stacked-on folder");
    fs::write(path, bytes).expect("write the stacked-on file");
}

/// The folders given to `read_stack_circles`: `001-a` and `002-b`.
fn folders(root: &Path) -> Vec<PathBuf> {
    vec![root.join("001-a"), root.join("002-b")]
}

/// A circle of `001-a` and `002-b` with reject `002-b` and starts `001-a`.
fn expected_circle() -> StackCircle {
    StackCircle {
        folders: vec!["001-a".to_owned(), "002-b".to_owned()],
        reject: "002-b".to_owned(),
        starts: vec!["001-a".to_owned()],
    }
}

/// What `002-b`'s stacked-on file is in one row.
#[derive(Clone, Copy)]
enum Second<'a> {
    /// The file holds this text.
    Text(&'a str),
    /// The file is missing.
    Missing,
    /// The file holds these bytes.
    Bytes(&'a [u8]),
}

/// Checks one row of "Circles on disk".
fn check_row(name: &str, second: Second<'_>, expected: &[StackCircle]) {
    let root = temp_folder(name);
    write_stacked_on(&root, "001-a", "002-b x overlap c");
    match second {
        Second::Text(text) => write_stacked_on(&root, "002-b", text),
        Second::Missing => {
            fs::create_dir_all(
                root.join("002-b")
                    .join("openspec")
                    .join("changes")
                    .join("002-b"),
            )
            .expect("create the stacked approval folder");
        }
        Second::Bytes(bytes) => write_stacked_on_bytes(&root, "002-b", bytes),
    }
    assert_eq!(read_stack_circles(&folders(&root)), expected, "row {name}");
}

/// Proves every row of "Circles on disk".
///
/// Covers: rust-storage/circles-on-disk
#[test]
fn circles_on_disk() {
    check_row(
        "holds_001_a_x",
        Second::Text("001-a x"),
        &[expected_circle()],
    );
    check_row("holds_nothing", Second::Text(""), &[]);
    check_row("missing", Second::Missing, &[]);
    check_row("invalid_utf8", Second::Bytes(&[0xff, b' ', b'x']), &[]);
}
