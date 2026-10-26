//! Proves init's output and tree against the goldens TypeScript printed.

mod support;

use std::fs;
use std::path::Path;

use osq_core::{Feature, Invocation};
use osq_feature_init::InitFeature;
use serde_json::Value;

use support::Scratch;

/// The cases both the TypeScript script and this test run.
const CASES: &str = include_str!("fixtures/golden/cases.json");
/// The `osq.toml` text init writes when a case names none.
const CONFIG_TEMPLATE: &str = include_str!("../src/osq.toml");

/// One folder or file the golden's tree section lists.
struct TreeEntry {
    /// The root-relative path with `/`.
    path: String,
    /// Whether the entry is a folder.
    folder: bool,
    /// The file's text, absent for a folder.
    text: Option<String>,
}

/// Proves every golden case's runs and resulting tree.
///
/// Covers: rust-init/init-equals-typescript-s
#[test]
fn init_equals_typescripts() {
    let cases: Vec<Value> = serde_json::from_str(CASES).expect("the cases parse");
    for case in cases {
        check_case(&case);
    }
}

/// Runs one case and compares its output and tree with its golden.
fn check_case(case: &Value) {
    let name = case["name"].as_str().expect("the case has a name");
    let scratch = Scratch::new(&format!("golden-{name}"));
    write_files(&scratch.path, case.get("files"));
    let config = case.get("toml").and_then(Value::as_str);
    if let Some(config) = config {
        support::write(&scratch.path, "osq.toml", config);
    }
    let mut sections = Vec::new();
    for (index, run) in case["runs"]
        .as_array()
        .expect("the case has runs")
        .iter()
        .enumerate()
    {
        let (args, before) = read_run(run);
        write_files(&scratch.path, before);
        let output = InitFeature::new()
            .run(&Invocation::new(&scratch.path, "init", args))
            .expect("the init run succeeds");
        let text = output.text.strip_suffix('\n').unwrap_or(&output.text);
        sections.push(format!("run {}:\n{text}", index + 1));
    }
    let expected_config = config.unwrap_or(CONFIG_TEMPLATE);
    let actual = fs::read_to_string(scratch.path.join("osq.toml")).expect("the config file reads");
    assert_eq!(actual, expected_config, "{name}: osq.toml");
    let mut entries = Vec::new();
    walk(&scratch.path, "", &mut entries);
    entries.sort_by(|left, right| left.path.cmp(&right.path));
    sections.push(format!("tree:\n{}", tree_lines(&entries).join("\n")));
    let actual = format!("{}\n", sections.join("\n"));
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/golden")
        .join(format!("{name}.txt"));
    let golden = fs::read_to_string(path).expect("the golden reads");
    assert_eq!(actual, golden, "{name}");
}

/// Reads a run's arguments and the files it writes first.
fn read_run(run: &Value) -> (Vec<String>, Option<&Value>) {
    match run {
        Value::Array(values) => (strings(values), None),
        Value::Object(object) => (
            strings(object["args"].as_array().expect("the run has args")),
            object.get("before"),
        ),
        _ => panic!("a run is a list or an object"),
    }
}

/// Reads a JSON string list as owned strings.
fn strings(values: &[Value]) -> Vec<String> {
    values
        .iter()
        .map(|value| value.as_str().expect("an argument is a string").to_owned())
        .collect()
}

/// Writes every file of a case's or run's `files` object.
fn write_files(root: &Path, files: Option<&Value>) {
    let Some(files) = files else {
        return;
    };
    for (relative, text) in files.as_object().expect("files is an object") {
        support::write(root, relative, text.as_str().expect("a file holds text"));
    }
}

/// Collects every folder and file under `folder`, relative to the case root.
fn walk(folder: &Path, relative: &str, entries: &mut Vec<TreeEntry>) {
    for entry in fs::read_dir(folder).expect("the tree folder reads") {
        let entry = entry.expect("the tree entry reads");
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = if relative.is_empty() {
            name
        } else {
            format!("{relative}/{name}")
        };
        let full = entry.path();
        if entry.file_type().expect("the entry type reads").is_dir() {
            entries.push(TreeEntry {
                path: path.clone(),
                folder: true,
                text: None,
            });
            walk(&full, &path, entries);
        } else {
            entries.push(TreeEntry {
                path,
                folder: false,
                text: Some(fs::read_to_string(&full).expect("the tree file reads")),
            });
        }
    }
}

/// Renders the tree entries in the golden script's form.
fn tree_lines(entries: &[TreeEntry]) -> Vec<String> {
    let mut lines = Vec::new();
    for entry in entries {
        if entry.folder {
            lines.push(format!("--- {}/", entry.path));
            continue;
        }
        lines.push(format!("--- {}", entry.path));
        if entry.path == "osq.toml" {
            lines.push("<config>".to_owned());
        } else {
            let text = entry.text.as_deref().expect("a file holds text");
            lines.push(serde_json::to_string(text).expect("the file text quotes"));
        }
    }
    lines
}
