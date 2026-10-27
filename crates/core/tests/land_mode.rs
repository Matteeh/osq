//! Proves `LandMode` reads and writes the land mode texts.

use osq_core::LandMode;

/// Covers: rust-core/land-mode-text
#[test]
fn land_mode_text() {
    let rows = [
        ("auto", Some(LandMode::Auto)),
        ("manual", Some(LandMode::Manual)),
        ("Manual", None),
        (" auto", None),
        ("", None),
    ];
    for (text, expected) in rows {
        let parsed = LandMode::parse(text);
        assert_eq!(parsed, expected, "parse {text:?}");
        if let Some(mode) = parsed {
            assert_eq!(mode.as_str(), text, "as_str of {text:?}");
        }
    }
}
