//! Proves a captured backtrace names this file and the line that captured it.

use std::backtrace::Backtrace;

/// Proves a captured backtrace names `backtrace_lines.rs` and its capture line.
///
/// Covers: rust-core/backtraces-name-file-and-line
#[test]
fn backtraces_name_file_and_line() {
    let (line, text) = (line!(), Backtrace::force_capture().to_string());
    let expected = format!("backtrace_lines.rs:{line}");
    assert!(
        text.contains(&expected),
        "backtrace does not name {expected}:\n{text}"
    );
}
