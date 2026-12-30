//! The living capability nodes of the graph document.
//!
//! Implements: rust-show/graph-document

use std::fs;
use std::path::{Path, PathBuf};

use osq_kernel_specs::read_sidecar;

use crate::json::Value;

/// Lists every living capability node and its name, in name order.
pub(super) fn list(root: &Path) -> (Vec<Value>, Vec<String>) {
    let specs = root.join("openspec").join("specs");
    let Ok(entries) = fs::read_dir(specs) else {
        return (Vec::new(), Vec::new());
    };
    let mut folders: Vec<(String, PathBuf)> = entries
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            if name.starts_with('_') || name.starts_with('.') {
                return None;
            }
            Some((name, entry.path()))
        })
        .collect();
    folders.sort_by(|left, right| left.0.cmp(&right.0));
    let mut values = Vec::new();
    let mut names = Vec::new();
    for (id, path) in folders {
        let Ok(spec) = fs::read_to_string(path.join("spec.md")) else {
            continue;
        };
        let group = read_sidecar(&path.join("osq.yml"))
            .ok()
            .map(|sidecar| sidecar.group);
        let value = Value::object(vec![
            ("kind", Value::string("capability")),
            ("id", Value::string(id.clone())),
            ("folderKey", Value::string(id.clone())),
            ("spec", Value::string(spec)),
            ("group", group.map_or(Value::Null, Value::string)),
        ]);
        names.push(id);
        values.push(value);
    }
    (values, names)
}
