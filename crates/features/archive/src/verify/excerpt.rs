//! The excerpt a red archive verify marker keeps, as `excerptVerifyOutput` does.

/// A line whose text, after leading whitespace, opens the failing-tests section.
const FAILING_TESTS_PREFIX: &str = "✖ failing tests:";

/// The excerpt of a run's output and its log, cut to the marker's limits.
///
/// Implements: rust-archive/archive-verify
pub(crate) fn excerpt_verify_output(
    output: &str,
    source: &str,
    max_lines: u64,
    max_chars: u64,
) -> String {
    let full_output = format!("Full output: {source}");
    let trimmed = output.trim_end();
    if trimmed.is_empty() {
        return format!("(no output)\n{full_output}");
    }
    let lines: Vec<&str> = trimmed.split('\n').collect();
    let max_lines = usize::try_from(max_lines).unwrap_or(usize::MAX);
    let max_chars = usize::try_from(max_chars).unwrap_or(usize::MAX);
    let mut start = lines.len().saturating_sub(max_lines);
    for (index, line) in lines.iter().enumerate().rev() {
        if line.trim_start().starts_with(FAILING_TESTS_PREFIX) {
            start = index;
            break;
        }
    }
    format!("{}\n{full_output}", kept(&lines[start..], max_chars))
}

/// Joins lines, each cut to `max_chars`, with newlines.
///
/// Implements: rust-archive/archive-verify
fn kept(lines: &[&str], max_chars: usize) -> String {
    lines
        .iter()
        .map(|line| cut(line, max_chars))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Keeps the first `max_chars` characters and counts the rest after them.
///
/// Implements: rust-archive/archive-verify
fn cut(line: &str, max_chars: usize) -> String {
    let length = line.chars().count();
    if length <= max_chars {
        return line.to_owned();
    }
    let kept: String = line.chars().take(max_chars).collect();
    format!("{kept}… ({} more characters)", length - max_chars)
}
