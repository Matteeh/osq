//! Proves the notices `approve` prints before its approval lines.

mod support;

use std::fmt::Write as _;

use support::{current_seal, run, scratch, valid_change, write};

/// One row of "Notices before the approval".
struct Row {
    /// The task's scope entry.
    scope: &'static str,
    /// Whether `osq.toml` sets `notices.rulePaths = ["prompts/**"]`.
    setting: bool,
    /// Whether the proposal's assumptions hold `It is fast.`
    assumption: bool,
    /// The lines printed before the approval lines.
    before: &'static [&'static str],
}

/// Proves `approve` prints notices only for red or amber notices.
///
/// Covers: rust-approve/notices-before-the-approval
#[test]
fn notices_before_the_approval() {
    let rows = [
        Row {
            scope: "AGENTS.md",
            setting: false,
            assumption: false,
            before: &[
                "Notices:",
                "  RED scope reaches osq's rules \u{2014} task 1: AGENTS.md",
            ],
        },
        Row {
            scope: "prompts/a.txt",
            setting: false,
            assumption: false,
            before: &[],
        },
        Row {
            scope: "prompts/a.txt",
            setting: true,
            assumption: false,
            before: &[
                "Notices:",
                "  RED scope reaches osq's rules \u{2014} task 1: prompts/a.txt",
            ],
        },
        Row {
            scope: "src/a.ts",
            setting: true,
            assumption: true,
            before: &[],
        },
    ];
    for (index, row) in rows.into_iter().enumerate() {
        let root = scratch(&format!("approve_notices_{index}"));
        valid_change(&root, "001-a");
        let task = format!(
            "---\ntitle: A\nverify: true\nscope:\n  - {}\nentry: []\nskills: []\n---\n\
             ## Acceptance\n\n- [ ] A\n",
            row.scope
        );
        write(&root, "openspec/changes/001-a/tasks/1.md", task);
        let proposal = if row.assumption {
            "---\ntitle: A\n---\n## Assumptions\n\n- It is fast.\n"
        } else {
            "---\ntitle: A\n---\n"
        };
        write(&root, "openspec/changes/001-a/proposal.md", proposal);
        if row.setting {
            write(
                &root,
                "osq.toml",
                "[notices]\nrulePaths = [\"prompts/**\"]\n",
            );
        }
        let result = run(&root, "1").unwrap_or_else(|error| panic!("row {index}: {error}"));
        let seal = current_seal(&root, "001-a");
        let mut expected = String::new();
        for line in row.before {
            expected.push_str(line);
            expected.push('\n');
        }
        let _ = write!(expected, "Approved 001 (001-a)\n  Hash: {seal}\n");
        assert_eq!(result.text, expected, "row {index}: {}", row.scope);
    }
}
