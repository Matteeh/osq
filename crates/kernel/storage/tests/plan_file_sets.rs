//! Proves the plan file set operations of one change folder.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use osq_kernel_storage::{PlanFileError, read_plan_files, replace_plan_files};

/// A fresh folder under the target's temp directory for one test.
fn fresh_folder(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("plan_file_sets")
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

/// Reads every file below `folder` into its relative path and bytes.
fn snapshot(folder: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    /// Walks one directory and adds its files to the snapshot.
    fn walk(root: &Path, dir: &Path, files: &mut BTreeMap<PathBuf, Vec<u8>>) {
        for entry in fs::read_dir(dir).expect("read the snapshot folder") {
            let entry = entry.expect("read the snapshot entry");
            let path = entry.path();
            if entry.file_type().expect("read the entry type").is_dir() {
                walk(root, &path, files);
                continue;
            }
            let relative = path
                .strip_prefix(root)
                .expect("strip the snapshot root")
                .to_owned();
            files.insert(relative, fs::read(&path).expect("read the snapshot file"));
        }
    }
    let mut files = BTreeMap::new();
    walk(folder, folder, &mut files);
    files
}

/// Builds a map of file paths to texts.
fn map(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(path, text)| ((*path).to_owned(), (*text).to_owned()))
        .collect()
}

/// Proves a plan is read whole and replaced by exactly the new files.
///
/// Covers: rust-storage/a-whole-plan-replaced
#[test]
fn a_whole_plan_replaced() {
    let folder = fresh_folder("whole_plan");
    write_raw(&folder.join("proposal.md"), "Old proposal.\n");
    write_raw(&folder.join("tasks/1.md"), "Old task.\n");
    write_raw(&folder.join(".run/manifest.json"), "{\"sealed\":false}\n");
    assert_eq!(
        read_plan_files(&folder).expect("read the plan files"),
        map(&[
            ("proposal.md", "Old proposal.\n"),
            ("tasks/1.md", "Old task.\n"),
        ]),
        "the initial plan files without .run"
    );
    let replacement = map(&[
        ("proposal.md", "New proposal.\n"),
        ("specs/a/spec.md", "A spec.\n"),
    ]);
    replace_plan_files(&folder, &replacement).expect("replace the plan files");
    assert_eq!(
        read_plan_files(&folder).expect("read the replaced plan files"),
        replacement,
        "the second read gives exactly the new files"
    );
    assert_eq!(
        fs::read_to_string(folder.join(".run/manifest.json")).expect("read the manifest"),
        "{\"sealed\":false}\n",
        "the folder's own .run is untouched"
    );
    assert!(
        !folder.join("tasks/1.md").exists(),
        "the replaced file was deleted"
    );
}

/// Proves a refused path leaves every file as it was.
///
/// Covers: rust-storage/a-refused-path-changes-nothing
#[test]
fn a_refused_path_changes_nothing() {
    let folder = fresh_folder("refused");
    write_raw(&folder.join("proposal.md"), "Keep.\n");
    write_raw(&folder.join(".run/approved"), "sealed\n");
    let before = snapshot(&folder);
    let refused = ["../x", "tasks/../../x", ".run/approved", "/x", "zz/", ""];
    for path in refused {
        let mut files = map(&[("a.md", "new")]);
        files.insert(path.to_owned(), "bad".to_owned());
        let error = replace_plan_files(&folder, &files).expect_err("refuses the path");
        assert!(
            matches!(error, PlanFileError::Outside(_)),
            "path {path:?} gives Outside: {error:?}"
        );
        assert_eq!(
            error.to_string(),
            format!("path outside the change folder: {path}"),
            "the refusal names {path:?}"
        );
        assert_eq!(snapshot(&folder), before, "no file changes after {path:?}");
    }
}

/// Proves reading and replacing a folder that does not exist fail.
///
/// Covers: rust-storage/a-plan-without-a-folder
#[test]
fn a_plan_without_a_folder() {
    let base = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("plan_file_sets")
        .join("without_folder");
    let _ = fs::remove_dir_all(&base);
    let missing = base.join("missing-change");
    assert!(
        read_plan_files(&missing).is_err(),
        "reading a missing folder fails"
    );
    let files = map(&[("proposal.md", "Text.\n")]);
    assert!(
        replace_plan_files(&missing, &files).is_err(),
        "replacing the files of a missing folder fails"
    );
    assert!(
        replace_plan_files(&missing, &BTreeMap::new()).is_err(),
        "replacing a missing folder with no files fails"
    );
    assert!(!missing.exists(), "the folder still does not exist");
}
