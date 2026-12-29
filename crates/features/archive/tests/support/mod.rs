//! Helpers shared by the archive feature's tests.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use osq_core::{Feature, FeatureError, Invocation, Output};
use osq_feature_archive::ArchiveFeature;

/// The fixture project every test copies.
pub fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/project")
}

/// A fresh scratch copy of the fixture under `CARGO_TARGET_TMPDIR`, named `name`.
pub fn scratch(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("archive_feature")
        .join(name);
    let _ = fs::remove_dir_all(&root);
    copy_tree(&fixture(), &root);
    root
}

/// Copies every file and folder under `from` into `to`.
pub fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).expect("create the copy's folder");
    for entry in fs::read_dir(from).expect("read the source folder") {
        let entry = entry.expect("read a source entry");
        let target = to.join(entry.file_name());
        if entry
            .file_type()
            .expect("read the source entry's type")
            .is_dir()
        {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).expect("copy the source file");
        }
    }
}

/// Runs the archive feature's `archive` command with `args` at `root`.
pub fn run(root: &Path, args: &[&str]) -> Result<Output, FeatureError> {
    let invocation = Invocation::new(
        root,
        "archive",
        args.iter().map(|arg| (*arg).to_owned()).collect(),
    );
    ArchiveFeature.run(&invocation)
}

/// Every folder with no bytes and every file with its bytes, by relative path.
#[allow(dead_code, reason = "not every archive test target inspects the tree")]
pub fn tree(root: &Path) -> BTreeMap<String, Option<Vec<u8>>> {
    let mut entries = BTreeMap::new();
    collect(root, root, &mut entries);
    entries
}

/// The tree without the archive's verify records and archived event: its logs
/// and `verify_ran` and `archived` lines.
#[allow(
    dead_code,
    reason = "not every archive test target proves a verify record"
)]
pub fn without_verify_records(
    entries: BTreeMap<String, Option<Vec<u8>>>,
) -> BTreeMap<String, Option<Vec<u8>>> {
    entries
        .into_iter()
        .filter_map(|(path, content)| {
            if is_logs_path(&path) {
                return None;
            }
            let Some(bytes) = content else {
                return Some((path, None));
            };
            if !Path::new(&path)
                .extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("jsonl"))
            {
                return Some((path, Some(bytes)));
            }
            let text = String::from_utf8(bytes).ok()?;
            let kept = without_record_lines(&text);
            (!kept.is_empty()).then(|| (path, Some(kept.into_bytes())))
        })
        .collect()
}

/// The body text without the lines that name an archived verify record or
/// the verifier file the scratch repository commits.
#[allow(
    dead_code,
    reason = "not every archive test target proves a verify record"
)]
pub fn without_verify_lines(text: &str) -> String {
    text.split_inclusive('\n')
        .filter(|chunk| {
            let line = chunk.trim_end_matches('\n');
            !line.contains("/.run/logs")
                && !line.ends_with("/.run/events/change.jsonl")
                && !line.ends_with("verify.cjs")
        })
        .collect()
}

/// Whether a project-relative path lies in a `.run/logs` folder.
#[allow(
    dead_code,
    reason = "not every archive test target proves a verify record"
)]
fn is_logs_path(path: &str) -> bool {
    path.split('/')
        .collect::<Vec<_>>()
        .windows(2)
        .any(|pair| pair[0] == ".run" && pair[1] == "logs")
}

/// An event file without its `verify_ran` and `archived` lines, keeping every
/// other byte.
#[allow(
    dead_code,
    reason = "not every archive test target proves a verify record"
)]
fn without_record_lines(text: &str) -> String {
    text.split_inclusive('\n')
        .filter(|chunk| !is_record_line(chunk.trim_end_matches('\n')))
        .collect()
}

/// Whether one event line is a `verify_ran` or `archived` event.
#[allow(
    dead_code,
    reason = "not every archive test target proves a verify record"
)]
fn is_record_line(line: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(line)
        .ok()
        .and_then(|value| {
            value
                .get("type")
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned)
        })
        .is_some_and(|kind| kind == "verify_ran" || kind == "archived")
}

/// Whether a project-relative path is a change's lock or its ignore file.
fn is_lock_file(path: &str) -> bool {
    path.split('/')
        .collect::<Vec<_>>()
        .windows(2)
        .any(|pair| pair[0] == ".run" && matches!(pair[1], "delivery.lock" | ".gitignore"))
}

/// Adds one folder's entries and then their descendants to `entries`.
#[allow(dead_code, reason = "not every archive test target inspects the tree")]
fn collect(root: &Path, dir: &Path, entries: &mut BTreeMap<String, Option<Vec<u8>>>) {
    let Ok(read) = fs::read_dir(dir) else {
        return;
    };
    for entry in read.flatten() {
        let path = entry.path();
        let relative = path
            .strip_prefix(root)
            .expect("the entry is under the root")
            .to_string_lossy()
            .replace('\\', "/");
        if is_lock_file(&relative) {
            continue;
        }
        if path.is_dir() {
            entries.insert(relative, None);
            collect(root, &path, entries);
        } else {
            entries.insert(
                relative,
                Some(fs::read(&path).expect("read the tree's file")),
            );
        }
    }
}
