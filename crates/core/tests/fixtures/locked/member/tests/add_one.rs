//! Checks the locked fixture's library from a test target.

/// Adds one through the library.
#[test]
fn add_one_adds_one() {
    assert_eq!(locked_fixture::add_one(1), 2);
}
