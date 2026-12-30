//! Reading `Departs from ADR <n>:` lines from a decisions section.

use crate::js_trim;
use crate::markdown::text::is_js_whitespace;

/// One departure line of a proposal's `## Decisions` section.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdrDeparture {
    /// The ADR number as the line writes it.
    pub number: String,
    /// The trimmed line without its list marker.
    pub text: String,
}

/// The `Departs from ADR <n>:` lines of a decisions section, in order.
///
/// Implements: rust-specs/adr-departures
#[must_use]
pub fn adr_departures(section: &str) -> Vec<AdrDeparture> {
    let mut departures = Vec::new();
    for line in section.split('\n') {
        let trimmed = js_trim(line);
        if trimmed.is_empty() {
            continue;
        }
        let text = without_list_marker(trimmed);
        let Some(number) = departure_number(text) else {
            continue;
        };
        departures.push(AdrDeparture {
            number: number.to_owned(),
            text: text.to_owned(),
        });
    }
    departures
}

/// A line without one leading Markdown list marker and its space.
fn without_list_marker(line: &str) -> &str {
    let Some(rest) = line.strip_prefix('-') else {
        return line;
    };
    if rest.chars().next().is_some_and(is_js_whitespace) {
        rest.trim_start_matches(is_js_whitespace)
    } else {
        line
    }
}

/// The ADR number of a `Departs from ADR <digits>:` line.
fn departure_number(line: &str) -> Option<&str> {
    let rest = line.strip_prefix("Departs from ADR")?;
    if !rest.chars().next().is_some_and(is_js_whitespace) {
        return None;
    }
    let rest = rest.trim_start_matches(is_js_whitespace);
    let digits = rest.chars().take_while(char::is_ascii_digit).count();
    if digits == 0 {
        return None;
    }
    let (number, after) = rest.split_at(digits);
    after.starts_with(':').then_some(number)
}
