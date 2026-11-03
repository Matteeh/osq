//! Helpers shared by the report feature's query tests.

use std::fs;
use std::path::{Path, PathBuf};

use osq_core::{Feature, FeatureError, Invocation, Output};
use osq_feature_report::ReportFeature;
use serde_json::Value;

/// One golden query case from `tests/fixtures/queries.json`.
#[derive(Debug)]
pub struct GoldenCase {
    /// The case's name.
    pub name: String,
    /// The group the case belongs to, `run` or `authorize`.
    pub group: String,
    /// The fixture folder the case runs on.
    pub fixture: String,
    /// The select argument, or `None` for the table list.
    pub select: Option<String>,
    /// `output` or `failed`.
    pub result: String,
    /// The expected output or error message.
    pub text: String,
}

/// The path of the crate's `tests/fixtures` folder.
fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

/// All golden cases, in file order.
pub fn golden_cases() -> Vec<GoldenCase> {
    let text = fs::read_to_string(fixtures().join("queries.json")).expect("the golden cases read");
    let cases: Vec<Value> = serde_json::from_str(&text).expect("the golden cases parse");
    cases
        .iter()
        .map(|case| GoldenCase {
            name: string(case, "name"),
            group: string(case, "group"),
            fixture: string(case, "fixture"),
            select: case
                .get("select")
                .and_then(Value::as_str)
                .map(str::to_owned),
            result: string(case, "result"),
            text: string(case, "text"),
        })
        .collect()
}

/// One string field of a golden case.
fn string(case: &Value, key: &str) -> String {
    case.get(key)
        .and_then(Value::as_str)
        .expect("the case field is a string")
        .to_owned()
}

/// A fresh scratch copy of a fixture, replacing any leftover folder of the name.
pub fn scratch(fixture: &str, name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("the scratch folder is created");
    copy_dir(&fixtures().join(fixture), &root);
    fs::canonicalize(root).expect("the scratch folder resolves")
}

/// Copies a folder's entries, files and subfolders alike, into `target`.
fn copy_dir(source: &Path, target: &Path) {
    for entry in fs::read_dir(source).expect("the fixture folder reads") {
        let entry = entry.expect("the directory entry reads");
        let destination = target.join(entry.file_name());
        if entry.file_type().expect("the entry type reads").is_dir() {
            fs::create_dir_all(&destination).expect("the destination folder is created");
            copy_dir(&entry.path(), &destination);
        } else {
            fs::copy(entry.path(), destination).expect("the file is copied");
        }
    }
}

/// Runs the report feature's `query` with an optional select.
pub fn run(root: &Path, select: Option<&str>) -> Result<Output, FeatureError> {
    let args = select.map_or_else(Vec::new, |text| vec![text.to_owned()]);
    ReportFeature.run(&Invocation::new(root, "query", args))
}
