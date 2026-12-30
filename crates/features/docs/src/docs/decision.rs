//! Decision pages: one page per architecture decision record.
//!
//! Implements: rust-docs/decision-pages

use std::fs;
use std::path::Path;

use osq_kernel_specs::{Adr, AppliesTo, DecisionRecords, js_trim, parse_frontmatter};
use serde::Serialize;

/// One decision page in the docs document.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct AdrPage {
    /// The decision's number.
    number: String,
    /// The decision's title.
    title: String,
    /// The decision's status.
    status: String,
    /// The decision's date, or null.
    date: Option<String>,
    /// The decision's path relative to the project.
    path: String,
    /// The decision's rule.
    rule: String,
    /// The decision's `applies_to` value, or null.
    applies_to: Option<AppliesTo>,
    /// The number of the decision that supersedes it, or null.
    superseded_by: Option<String>,
    /// The living capabilities it governs.
    capabilities: Vec<String>,
    /// The file's text below its frontmatter and first title, trimmed.
    body: String,
}

/// Builds one page for each decision, in number order.
///
/// Implements: rust-docs/decision-pages
pub(super) fn pages(root: &Path, living: &[String], records: &DecisionRecords) -> Vec<AdrPage> {
    records
        .adrs
        .iter()
        .map(|adr| page(root, living, adr))
        .collect()
}

/// Builds one decision's page.
fn page(root: &Path, living: &[String], adr: &Adr) -> AdrPage {
    let body = fs::read_to_string(root.join(&adr.path))
        .map_or_else(|_| String::new(), |content| adr_body(&content));
    AdrPage {
        number: adr.number.clone(),
        title: adr.title.clone(),
        status: adr.status.clone(),
        date: adr.date.clone(),
        path: adr.path.clone(),
        rule: adr.rule.clone(),
        applies_to: adr.applies_to.clone(),
        superseded_by: adr.superseded_by.clone(),
        capabilities: capabilities_for(&adr.governs, living),
        body,
    }
}

/// The capabilities an ADR applies to: every living one, its governs, or none.
fn capabilities_for(governs: &AppliesTo, living: &[String]) -> Vec<String> {
    match governs {
        AppliesTo::All => living.to_vec(),
        AppliesTo::Capabilities(names) => names.clone(),
    }
}

/// The file text below its frontmatter without the first `# ` line, trimmed.
fn adr_body(content: &str) -> String {
    let Ok(frontmatter) = parse_frontmatter(content) else {
        return String::new();
    };
    let mut lines: Vec<&str> = frontmatter
        .body
        .split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
        .collect();
    if let Some(index) = lines.iter().position(|line| is_title_line(line)) {
        lines.remove(index);
    }
    js_trim(&lines.join("\n")).to_owned()
}

/// Whether a line starts with `#` and one whitespace character.
fn is_title_line(line: &str) -> bool {
    line.strip_prefix('#')
        .and_then(|rest| rest.chars().next())
        .is_some_and(char::is_whitespace)
}
