//! Reading the stacked approvals that wait for each other from disk.
//!
//! Storage reads each stacked folder's `.run/stacked-on` lines and hands
//! them to core's [`stack_circles`]. It reads no git and writes nothing.
//!
//! Implements: rust-storage/stack-circles

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use osq_core::{StackCircle, parse_stacked_on, stack_circles};

/// Reads the circles among the given stacked approval folders.
///
/// Each path is a stacked approval `<path>/<f>`, whose lines are those of
/// `<path>/<f>/openspec/changes/<f>/.run/stacked-on`. A folder whose file is
/// missing or cannot be read as text is left out.
///
/// Implements: rust-storage/stack-circles
#[must_use]
pub fn read_stack_circles(folders: &[PathBuf]) -> Vec<StackCircle> {
    let mut stacked = BTreeMap::new();
    for path in folders {
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        let file = path
            .join("openspec")
            .join("changes")
            .join(name)
            .join(".run")
            .join("stacked-on");
        let Ok(text) = fs::read_to_string(&file) else {
            continue;
        };
        stacked.insert(name.to_owned(), parse_stacked_on(&text));
    }
    stack_circles(stacked)
}
