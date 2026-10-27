//! Proves the helper that removes doctor's stray-processes line from test output.

mod support;

use support::without_strays;

/// The rows of "Stray line removed", as text and result.
const ROWS: &[(&str, &str)] = &[
    (
        "[ok] a\n[warn] stray-processes: 1 stray process: x\n",
        "[ok] a\n",
    ),
    (
        "[fail] b\n[warn] stray-processes: 1 stray process: x",
        "[fail] b",
    ),
    ("[ok] a\n", "[ok] a\n"),
    (
        "[warn] stray-processes: x\n[ok] a\n",
        "[warn] stray-processes: x\n[ok] a\n",
    ),
    ("[warn] stray-processes: x\n", ""),
];

/// Proves every row of "Stray line removed".
///
/// Covers: rust-doctor/stray-line-removed
#[test]
fn stray_line_removed() {
    for (text, expected) in ROWS {
        assert_eq!(expected.to_owned(), without_strays(text), "text {text:?}");
    }
}
