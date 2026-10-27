//! Proves the land mode findings lint reports on a change's proposal.

mod copy;
mod support;

use osq_core::FeatureError;

use support::{run, write};

/// The proposal file every row writes.
const PROP: &str = "openspec/changes/001-clean/proposal.md";
/// The proposal body after the frontmatter.
const BODY: &str = "## Goal\n\nSum a list.\n\n## Surface\n\nNone\n";
/// The invalid land value message.
const INVALID: &str = "proposal.md's land must be auto or manual";
/// The try-on-auto message.
const TRY_AUTO: &str = "proposal.md sets try while land is auto; set land: manual or remove try";

/// One row of "Land findings".
struct Row {
    /// The scratch root's folder name for this row.
    name: &'static str,
    /// The frontmatter lines the row writes.
    lines: &'static str,
    /// The row's `osq.toml`, when it writes one.
    osq_toml: Option<&'static str>,
    /// The row's output or failure message.
    result: Result<String, String>,
}

/// A proposal with `lines` in its frontmatter and the clean body.
fn proposal(lines: &str) -> String {
    format!("---\nverify: cargo test -p delta\n{lines}---\n{BODY}")
}

/// The failure text for one land finding with `message`.
fn error(message: &str) -> String {
    format!("001-clean: 1 finding\n001-clean: error {PROP}: {message}")
}

/// Every row of "Land findings", in the scenario's order.
fn rows() -> Vec<Row> {
    vec![
        Row {
            name: "manual_try",
            lines: "land: manual\ntry: pnpm preview\n",
            osq_toml: None,
            result: Ok("001-clean: valid\n".to_owned()),
        },
        Row {
            name: "auto",
            lines: "land: auto\n",
            osq_toml: None,
            result: Ok("001-clean: valid\n".to_owned()),
        },
        Row {
            name: "invalid",
            lines: "land: later\n",
            osq_toml: None,
            result: Err(error(INVALID)),
        },
        Row {
            name: "auto_try",
            lines: "land: auto\ntry: pnpm preview\n",
            osq_toml: None,
            result: Err(error(TRY_AUTO)),
        },
        Row {
            name: "try_default_auto",
            lines: "try: pnpm preview\n",
            osq_toml: None,
            result: Err(error(TRY_AUTO)),
        },
        Row {
            name: "try_default_manual",
            lines: "try: pnpm preview\n",
            osq_toml: Some("[land]\ndefault = \"manual\"\n"),
            result: Ok("001-clean: valid\n".to_owned()),
        },
    ]
}

/// Proves every row of "Land findings" on its own copy of the fixture.
///
/// Covers: rust-lint/land-findings
#[test]
fn lint_land_mode() {
    for row in rows() {
        let root = copy::fixture(&format!("lint_land_mode/{}", row.name));
        write(&root, PROP, proposal(row.lines));
        if let Some(osq_toml) = row.osq_toml {
            write(&root, "osq.toml", osq_toml);
        }
        assert_result(&root, &row);
    }
}

/// Checks one row's output or failure against the scratch root.
fn assert_result(root: &std::path::Path, row: &Row) {
    match (run(root, "1"), &row.result) {
        (Ok(output), Ok(text)) => assert_eq!(&output.text, text, "{}", row.name),
        (Err(error), Err(text)) => match error {
            FeatureError::Failed {
                command, message, ..
            } => {
                assert_eq!(command, "lint", "{}: command", row.name);
                assert_eq!(&message, text, "{}", row.name);
            }
            other => panic!("{}: expected a failed error, got {other:?}", row.name),
        },
        (result, _) => panic!("{}: unexpected result {result:?}", row.name),
    }
}
