//! Scanning a workspace's `Cargo.lock` for async runtimes below the server.

use crate::scan::ScanError;
use crate::workspace::{read_text, workspace_members};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::Path;

/// The lock file's name.
pub(crate) const LOCK: &str = "Cargo.lock";
/// A member manifest's name.
pub(crate) const MANIFEST: &str = "Cargo.toml";
/// The `[package]` table header.
const PACKAGE_TABLE: &str = "[package]";
/// A `Cargo.lock` package entry header.
const LOCK_PACKAGE: &str = "[[package]]";
/// The key naming a package.
const NAME_KEY: &str = "name";
/// The key listing a lock package's dependencies.
const DEPENDENCIES_KEY: &str = "dependencies";
/// The async runtime package names ADR 032 forbids below the server.
const RUNTIMES: &[&str] = &["async-std", "smol", "tokio"];
/// The member path prefixes ADR 032 governs.
const GUARDED_MEMBERS: &[&str] = &["crates/core", "crates/kernel/", "crates/features/"];

/// One core, kernel or feature crate that reaches an async runtime.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AsyncDependency {
    /// The member's package name.
    pub member: String,
    /// The package names from the member to the runtime, inclusive.
    pub path: Vec<String>,
}

/// Returns every core, kernel or feature member that reaches an async runtime.
///
/// The members are sorted by package name, and each path names the packages
/// from the member to the runtime.
///
/// # Errors
///
/// Returns `ScanError::Read` for a missing or unreadable manifest or lock, and
/// `ScanError::Manifest` for a member manifest without a package name.
///
/// Implements: rust-linter/async-runtime-gate
pub fn workspace_async_runtimes(root: &Path) -> Result<Vec<AsyncDependency>, ScanError> {
    let members = workspace_members(root)?;
    let lock_path = root.join(LOCK);
    let graph = parse_lock(&read_text(&lock_path)?);
    let mut dependencies = Vec::new();
    for member in members {
        if !is_guarded(&member) {
            continue;
        }
        let name = member_package_name(&root.join(&member).join(MANIFEST))?;
        if let Some(path) = runtime_path(&graph, &name) {
            dependencies.push(AsyncDependency { member: name, path });
        }
    }
    dependencies.sort_by(|left, right| left.member.cmp(&right.member));
    Ok(dependencies)
}

/// Whether a member path is a core, kernel or feature crate.
fn is_guarded(member: &str) -> bool {
    GUARDED_MEMBERS
        .iter()
        .any(|prefix| member.starts_with(prefix))
}

/// Returns the member's package name, naming its manifest when it cannot.
pub(crate) fn member_package_name(path: &Path) -> Result<String, ScanError> {
    let manifest = read_text(path)?;
    package_name(&manifest).map_err(|message| ScanError::Manifest {
        path: path.to_path_buf(),
        message,
    })
}

/// Reads the `name` of a manifest's `[package]` table.
fn package_name(manifest: &str) -> Result<String, String> {
    let mut in_package = false;
    for line in manifest.lines() {
        let code = strip_comment(line).trim();
        if code.starts_with('[') {
            in_package = code == PACKAGE_TABLE;
        } else if in_package && let Some(value) = value_after(code, NAME_KEY) {
            return quoted_strings(value)
                .into_iter()
                .next()
                .ok_or_else(|| "the [package] table has no quoted name".to_owned());
        }
    }
    Err("the manifest has no [package] name".to_owned())
}

/// Reads a lock's package graph, keyed by package name.
pub(crate) fn parse_lock(lock: &str) -> BTreeMap<String, Vec<String>> {
    let packages = lock
        .split_once(LOCK_PACKAGE)
        .map_or("", |(_, packages)| packages);
    let mut graph: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for block in packages.split(LOCK_PACKAGE) {
        let Some((name, dependencies)) = package_entry(block) else {
            continue;
        };
        graph.entry(name).or_default().extend(dependencies);
    }
    graph
}

/// Reads one lock package block's name and dependency names.
fn package_entry(block: &str) -> Option<(String, Vec<String>)> {
    let value = block
        .lines()
        .find_map(|line| value_after(line.trim(), NAME_KEY))?;
    let name = quoted_strings(value).into_iter().next()?;
    Some((name, dependency_list(block)))
}

/// Reads the names in a lock package block's `dependencies` array.
fn dependency_list(block: &str) -> Vec<String> {
    let Some((_, after_key)) = block.split_once(DEPENDENCIES_KEY) else {
        return Vec::new();
    };
    let Some((_, after_open)) = after_key.split_once('[') else {
        return Vec::new();
    };
    let Some((body, _)) = after_open.split_once(']') else {
        return Vec::new();
    };
    dependency_names(body)
}

/// Reads dependency names from an array body, dropping version suffixes.
fn dependency_names(text: &str) -> Vec<String> {
    quoted_strings(text)
        .iter()
        .map(|item| item.split_whitespace().next().unwrap_or(item).to_owned())
        .collect()
}

/// Returns the shortest path from `member` to a runtime, if one exists.
fn runtime_path(graph: &BTreeMap<String, Vec<String>>, member: &str) -> Option<Vec<String>> {
    let mut queue = VecDeque::from([vec![member.to_owned()]]);
    let mut seen = BTreeSet::from([member.to_owned()]);
    while let Some(path) = queue.pop_front() {
        let name = path.last().expect("a queued path is never empty");
        if RUNTIMES.contains(&name.as_str()) {
            return Some(path);
        }
        let Some(dependencies) = graph.get(name) else {
            continue;
        };
        for dependency in dependencies {
            if seen.insert(dependency.clone()) {
                let mut next = path.clone();
                next.push(dependency.clone());
                queue.push_back(next);
            }
        }
    }
    None
}

/// Returns the text after a `key =` on a line, if the line holds one.
pub(crate) fn value_after<'line>(line: &'line str, key: &str) -> Option<&'line str> {
    let rest = line.strip_prefix(key)?;
    let rest = rest.trim_start();
    let rest = rest.strip_prefix('=')?;
    Some(rest.trim_start())
}

/// Returns a line without its `#` comment.
pub(crate) fn strip_comment(line: &str) -> &str {
    match line.find('#') {
        Some(index) => &line[..index],
        None => line,
    }
}

/// Reads the double-quoted strings of a text.
fn quoted_strings(text: &str) -> Vec<String> {
    text.split('"')
        .enumerate()
        .filter(|(index, _)| index % 2 == 1)
        .map(|(_, part)| part.to_owned())
        .collect()
}
