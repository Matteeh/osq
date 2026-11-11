//! Reading the dependency names a manifest's text declares.
//!
//! These are pure functions over text with no IO and no other module of the
//! crate (ADR 023).

use std::collections::BTreeSet;

use toml::{Table, Value};

/// The four `package.json` sections whose keys are dependency names.
const PACKAGE_SECTIONS: [&str; 4] = [
    "dependencies",
    "devDependencies",
    "peerDependencies",
    "optionalDependencies",
];

/// The five Cargo table names whose keys declare crates.
const CARGO_TABLES: [&str; 5] = [
    "dependencies",
    "dev-dependencies",
    "build-dependencies",
    "dev_dependencies",
    "build_dependencies",
];

/// The names `text` declares, read as the manifest its file name names.
///
/// Gives `None` for a file name that is not a manifest. A `package.json` never
/// gives an error; a `Cargo.toml` the parser refuses gives the line to report.
///
/// Implements: rust-run/manifest-dependency-names
pub(crate) fn names(file_name: &str, text: &str) -> Option<Result<Vec<String>, String>> {
    match file_name {
        "package.json" => Some(Ok(package_names(text))),
        "Cargo.toml" => Some(cargo_names(text)),
        _ => None,
    }
}

/// The sorted, distinct keys of the four dependency sections of a package
/// manifest.
///
/// Implements: rust-run/manifest-dependency-names
pub(crate) fn package_names(text: &str) -> Vec<String> {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(text) else {
        return Vec::new();
    };
    let Some(data) = value.as_object() else {
        return Vec::new();
    };
    let mut names = BTreeSet::new();
    for section in PACKAGE_SECTIONS {
        let Some(record) = data.get(section).and_then(serde_json::Value::as_object) else {
            continue;
        };
        names.extend(record.keys().cloned());
    }
    names.into_iter().collect()
}

/// The sorted, distinct crate names a Cargo manifest declares, or the error
/// reading it gives.
///
/// Implements: rust-run/manifest-dependency-names
pub(crate) fn cargo_names(text: &str) -> Result<Vec<String>, String> {
    let table = match text.parse::<Table>() {
        Ok(table) => table,
        Err(error) => return Err(error_line(text, &error)),
    };
    let mut names = BTreeSet::new();
    for key in CARGO_TABLES {
        if let Some(dependencies) = table.get(key).and_then(Value::as_table) {
            names.extend(table_names(dependencies));
        }
    }
    if let Some(dependencies) = workspace_dependencies(&table) {
        names.extend(table_names(dependencies));
    }
    if let Some(targets) = table.get("target").and_then(Value::as_table) {
        for platform in targets.values().filter_map(Value::as_table) {
            for key in CARGO_TABLES {
                if let Some(dependencies) = platform.get(key).and_then(Value::as_table) {
                    names.extend(table_names(dependencies));
                }
            }
        }
    }
    Ok(names.into_iter().collect())
}

/// The `workspace.dependencies` table, which alone is a dependency table under
/// `workspace`.
fn workspace_dependencies(table: &Table) -> Option<&Table> {
    table
        .get("workspace")
        .and_then(Value::as_table)
        .and_then(|workspace| workspace.get("dependencies"))
        .and_then(Value::as_table)
}

/// The crate names one dependency table's keys declare.
fn table_names(dependencies: &Table) -> Vec<String> {
    dependencies
        .iter()
        .map(|(key, value)| package_name(value).unwrap_or_else(|| key.clone()))
        .collect()
}

/// The `package` string of one dependency value, when its table has one.
fn package_name(value: &Value) -> Option<String> {
    value
        .as_table()?
        .get("package")?
        .as_str()
        .map(str::to_owned)
}

/// The `line <n>: cannot read this TOML` text for one parser error.
fn error_line(text: &str, error: &toml::de::Error) -> String {
    let line = error.span().map_or(1, |span| {
        let before = text.get(..span.start).unwrap_or_default();
        1 + before
            .chars()
            .filter(|character| *character == '\n')
            .count()
    });
    format!("line {line}: cannot read this TOML")
}
