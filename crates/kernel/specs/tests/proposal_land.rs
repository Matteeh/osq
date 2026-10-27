//! Proves `read_proposal_land` reads a proposal's `land` and `try` keys.

use osq_kernel_specs::{LandField, ProposalLand, read_proposal_land};

/// The expected result of one "Land keys read" row.
type Row = (LandField, Option<&'static str>);

/// Covers: rust-specs/land-keys-read
#[test]
fn land_keys_read() {
    let rows: [(&str, Row); 8] = [
        ("", (LandField::Absent, None)),
        (
            "land: auto\n",
            (LandField::Mode(osq_core::LandMode::Auto), None),
        ),
        (
            "land: \" manual \"\n",
            (LandField::Mode(osq_core::LandMode::Manual), None),
        ),
        (
            "land: manual\ntry: pnpm preview\n",
            (
                LandField::Mode(osq_core::LandMode::Manual),
                Some("pnpm preview"),
            ),
        ),
        ("land: later\n", (LandField::Invalid, None)),
        ("land: true\n", (LandField::Invalid, None)),
        ("try: \"  \"\n", (LandField::Absent, None)),
        ("try: 3\n", (LandField::Absent, None)),
    ];
    for (lines, (land, try_text)) in rows {
        let text = format!("---\ntitle: A\n{lines}---\n");
        let expected = ProposalLand {
            land,
            try_text: try_text.map(str::to_string),
        };
        assert_eq!(
            read_proposal_land(&text),
            expected,
            "proposal with {lines:?}"
        );
    }
}

/// Covers: rust-specs/land-keys-without-frontmatter
#[test]
fn land_keys_without_frontmatter() {
    let expected = ProposalLand {
        land: LandField::Absent,
        try_text: None,
    };
    for text in ["## Goal\n", "---\nland: [\n---\n"] {
        assert_eq!(read_proposal_land(text), expected, "proposal {text:?}");
    }
}
