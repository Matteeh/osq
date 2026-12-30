//! Proves the plan files of a change folder.

use std::fs;
use std::path::{Path, PathBuf};

use osq_kernel_storage::{
    PlanFileError, awaits_approval, delete_plan_file, list_plan_files, read_plan_file,
    write_plan_file,
};

/// Every path refused by "Paths outside the plan".
const OUTSIDE_PATHS: [&str; 15] = [
    "",
    ".",
    "../beside/x.md",
    "/tmp/x.md",
    "tasks/../../beside/x.md",
    "tasks//1.md",
    "tasks/",
    "a\\b.md",
    "a\0b.md",
    ".run/approved",
    ".RUN/approved",
    "escape/x.md",
    "escape/new.md",
    "out.md",
    "dangling.md",
];

/// A fresh folder under the target's temp directory for one test.
fn fresh_folder(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("plan_files")
        .join(name);
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("create the fixture folder");
    folder
}

/// Writes a file directly, creating its parent folders.
fn write_raw(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("get the fixture file parent"))
        .expect("create the fixture file parent");
    fs::write(path, text).expect("write the fixture file");
}

/// Proves the files of a plan round trip through write, list, read and delete.
///
/// Covers: rust-storage/plan-files-round-trip
#[cfg(unix)]
#[test]
fn plan_files_round_trip() {
    let folder = fresh_folder("round_trip");
    let proposal = "---\ntitle: Round trip\n---\n# Proposal\n";
    write_raw(&folder.join("proposal.md"), proposal);
    write_raw(&folder.join(".run/manifest.json"), "{}");
    std::os::unix::fs::symlink("proposal.md", folder.join("link.md"))
        .expect("create the fixture link");
    let big = "å".repeat(500_000);
    write_plan_file(&folder, "tasks/2.md", &big).expect("write the big file");
    write_plan_file(&folder, "specs/a/spec.md", "").expect("write the empty file");
    write_plan_file(&folder, "tasks/.run/x", "inside").expect("write the nested .run file");
    assert_eq!(
        list_plan_files(&folder).expect("list the plan files"),
        [
            "proposal.md",
            "specs/a/spec.md",
            "tasks/.run/x",
            "tasks/2.md"
        ],
        "sorted plan files without links or the root .run"
    );
    assert_eq!(
        read_plan_file(&folder, "tasks/2.md").expect("read the big file"),
        big
    );
    assert_eq!(
        read_plan_file(&folder, "specs/a/spec.md").expect("read the empty file"),
        ""
    );
    assert_eq!(
        read_plan_file(&folder, "tasks/.run/x").expect("read the nested .run file"),
        "inside"
    );
    assert_eq!(
        read_plan_file(&folder, "link.md").expect("read through the link"),
        proposal
    );
    let second = "second text\n";
    write_plan_file(&folder, "tasks/2.md", second).expect("rewrite the file");
    assert_eq!(
        read_plan_file(&folder, "tasks/2.md").expect("read the rewritten file"),
        second
    );
    delete_plan_file(&folder, "tasks/2.md").expect("delete the file");
    let missing = "file not found: tasks/2.md";
    assert_eq!(
        read_plan_file(&folder, "tasks/2.md")
            .expect_err("read the deleted file")
            .to_string(),
        missing
    );
    let error = delete_plan_file(&folder, "tasks/2.md").expect_err("delete the deleted file");
    assert!(matches!(error, PlanFileError::Missing(_)));
    assert_eq!(error.to_string(), missing);
}

/// A change folder and its neighbor with escaping links for the outside rows.
#[cfg(unix)]
fn outside_folders(name: &str) -> (PathBuf, PathBuf) {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("plan_files")
        .join(name);
    let _ = fs::remove_dir_all(&root);
    let folder = root.join("change");
    let beside = root.join("beside");
    fs::create_dir_all(folder.join(".run")).expect("create the change folder");
    fs::create_dir_all(&beside).expect("create the beside folder");
    write_raw(&folder.join(".run/approved"), "sealed");
    write_raw(&folder.join("proposal.md"), "keep");
    write_raw(&beside.join("x.md"), "beside");
    std::os::unix::fs::symlink(&beside, folder.join("escape")).expect("link the beside folder");
    std::os::unix::fs::symlink(beside.join("x.md"), folder.join("out.md"))
        .expect("link the beside file");
    std::os::unix::fs::symlink(beside.join("missing.md"), folder.join("dangling.md"))
        .expect("link the missing file");
    (folder, beside)
}

/// Every entry below a folder with its kind and content, symlinks unfollowed.
fn tree_snapshot(root: &Path) -> Vec<(String, String)> {
    /// Walks one directory and appends its entries to the snapshot.
    fn walk(root: &Path, dir: &Path, entries: &mut Vec<(String, String)>) {
        for entry in fs::read_dir(dir).expect("read the tree directory") {
            let entry = entry.expect("read the tree entry");
            let path = entry.path();
            let relative = path
                .strip_prefix(root)
                .expect("strip the tree root")
                .to_string_lossy()
                .into_owned();
            let metadata = fs::symlink_metadata(&path).expect("read the entry metadata");
            if metadata.file_type().is_symlink() {
                let target = fs::read_link(&path).expect("read the link target");
                entries.push((relative, format!("link:{}", target.display())));
            } else if metadata.is_dir() {
                entries.push((relative.clone(), String::from("dir")));
                walk(root, &path, entries);
            } else {
                let bytes = fs::read(&path).expect("read the tree file");
                entries.push((relative, format!("file:{bytes:?}")));
            }
        }
    }
    let mut entries = Vec::new();
    walk(root, root, &mut entries);
    entries.sort();
    entries
}

/// Proves every path outside a change folder is refused before anything changes.
///
/// Covers: rust-storage/paths-outside-the-plan
#[cfg(unix)]
#[test]
fn paths_outside_the_plan() {
    let (folder, beside) = outside_folders("outside");
    let before = (tree_snapshot(&folder), tree_snapshot(&beside));
    for path in OUTSIDE_PATHS {
        let expected = format!("path outside the change folder: {path}");
        let read = read_plan_file(&folder, path).expect_err("read refuses");
        assert!(matches!(read, PlanFileError::Outside(_)), "read {path:?}");
        assert_eq!(read.to_string(), expected, "read {path:?}");
        let write = write_plan_file(&folder, path, "changed").expect_err("write refuses");
        assert!(matches!(write, PlanFileError::Outside(_)), "write {path:?}");
        assert_eq!(write.to_string(), expected, "write {path:?}");
        let delete = delete_plan_file(&folder, path).expect_err("delete refuses");
        assert!(
            matches!(delete, PlanFileError::Outside(_)),
            "delete {path:?}"
        );
        assert_eq!(delete.to_string(), expected, "delete {path:?}");
        let after = (tree_snapshot(&folder), tree_snapshot(&beside));
        assert_eq!(after, before, "after path {path:?}");
    }
}

/// Asserts an operation fails with a text that starts with the path and `: `.
fn assert_path_failure<T>(path: &str, result: Result<T, PlanFileError>) {
    let Err(error) = result else {
        panic!("expected a failure for {path}");
    };
    let text = error.to_string();
    let prefix = format!("{path}: ");
    assert!(
        text.starts_with(&prefix),
        "error {text:?} should start with {prefix:?}"
    );
    assert!(
        std::error::Error::source(&error).is_some(),
        "error {text:?} should name its source"
    );
}

/// Proves unusable plan files fail naming the path.
///
/// Covers: rust-storage/plan-files-that-cannot-be-used
#[test]
fn plan_files_that_cannot_be_used() {
    let folder = fresh_folder("unusable");
    fs::write(folder.join("bad.bin"), [0xff, 0xfe]).expect("write the non UTF-8 file");
    fs::create_dir(folder.join("tasks")).expect("create the tasks folder");
    write_raw(&folder.join("proposal.md"), "proposal");
    assert_path_failure("bad.bin", read_plan_file(&folder, "bad.bin"));
    assert_path_failure("tasks", write_plan_file(&folder, "tasks", "text"));
    assert_path_failure("tasks", delete_plan_file(&folder, "tasks"));
    assert_path_failure(
        "proposal.md/x",
        write_plan_file(&folder, "proposal.md/x", "text"),
    );
    let missing = folder.join("missing-change");
    assert_path_failure(&missing.display().to_string(), list_plan_files(&missing));
}

/// Proves approval waiting flips when `.run/approved` is written.
///
/// Covers: rust-storage/a-change-that-waits
#[test]
fn a_change_that_waits() {
    let folder = fresh_folder("awaits");
    assert!(awaits_approval(&folder), "no approval yet");
    write_raw(&folder.join(".run/approved"), "");
    assert!(!awaits_approval(&folder), "approved");
}
