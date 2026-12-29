//! Finding the text of a delta spec that archiving leaves out.

use super::finding::{FindingCode, SpecFinding};
use crate::markdown::requirement::requirement_header_text;
use crate::markdown::text::{fence_mask, is_top_level_heading, js_trim, normalize_document};

/// True when a `##` heading is an ADDED or MODIFIED Requirements section.
fn is_requirement_section(line: &str) -> bool {
    let title = js_trim(line.strip_prefix("##").unwrap_or_default());
    title.eq_ignore_ascii_case("ADDED Requirements")
        || title.eq_ignore_ascii_case("MODIFIED Requirements")
}

/// True when a line holds only whitespace.
fn is_blank(line: &str) -> bool {
    js_trim(line).is_empty()
}

/// True for a document title line above the first `##` heading.
fn is_title_line(line: &str) -> bool {
    line.starts_with("# ")
}

/// Adds the finding for each place in the delta that holds text archiving drops.
pub(crate) fn text_outside_findings(file: &str, text: &str, findings: &mut Vec<SpecFinding>) {
    let normalized = normalize_document(text);
    let lines: Vec<&str> = normalized.split('\n').collect();
    let mask = fence_mask(&lines);
    let mut above_first_heading = true;
    let mut place = true;
    for (index, line) in lines.iter().enumerate() {
        if !mask[index] && is_top_level_heading(line) {
            above_first_heading = false;
            place = is_requirement_section(line);
            continue;
        }
        if !mask[index] && requirement_header_text(line).is_some() {
            place = false;
            continue;
        }
        if !place || is_blank(line) {
            continue;
        }
        if above_first_heading && is_title_line(line) {
            continue;
        }
        findings.push(SpecFinding::new(
            FindingCode::TextOutsideRequirement,
            file,
            index + 1,
            None,
            "the delta holds text that archiving leaves out".to_string(),
        ));
        place = false;
    }
}
