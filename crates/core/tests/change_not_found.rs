//! Proves core's not-found text names the input and the accepted forms.

use osq_core::ChangeNotFound;

/// Proves "Change not found text", one row at a time, with its `Error`
/// implementation.
///
/// Covers: rust-core/change-not-found-text
#[test]
fn change_not_found_text() {
    let forms = "give the change's number, such as 7 or 007, or its full folder name";
    let slug_forms = "give the change's number, such as 7 or 007, its full folder name, or that name without its number";
    let rows = [
        ("9", false, forms),
        ("  7  ", false, forms),
        ("001-alpha-x", false, forms),
        ("alpha", true, slug_forms),
    ];
    for (input, slug, forms) in rows {
        let error = ChangeNotFound::new(input, slug);
        let _: &dyn std::error::Error = &error;
        let expected = format!("no change matches \"{input}\"; {forms}");
        assert_eq!(
            error.to_string(),
            expected,
            "{input:?} as slug {slug} displayed the wrong text"
        );
    }
}
