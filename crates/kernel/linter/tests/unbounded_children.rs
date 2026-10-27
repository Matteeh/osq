//! Text scan tests for child commands that never end on their own.

use osq_kernel_linter::{UnboundedChild, unbounded_children};

/// The colon loop form.
const WHILE_COLON: &str = concat!("while", " :");
/// The literal-true loop form.
const WHILE_TRUE: &str = concat!("while", " true");
/// The endless sleep form.
const SLEEP_INFINITY: &str = concat!("sleep", " infinity");
/// The followed-file form.
const TAIL_F: &str = concat!("tail", " -f");
/// The repeated-timer form.
const SET_INTERVAL: &str = concat!("set", "Interval(() => {})");
/// The git hook form.
const FS_MONITOR: &str = concat!("core.fsmonitor", " sleep");

/// One row of the "Child command forms" table.
struct Row {
    /// The text the scan reads.
    text: &'static str,
    /// The findings expected, as lines and forms.
    findings: &'static [(usize, &'static str)],
}

/// The rows of the "Child command forms" table.
const ROWS: &[Row] = &[
    Row {
        text: concat!("trap '' TERM; while", " :; do :; done"),
        findings: &[(1, WHILE_COLON)],
    },
    Row {
        text: concat!("a\nwhile", " true; do sleep 1; done\n"),
        findings: &[(2, WHILE_TRUE)],
    },
    Row {
        text: SLEEP_INFINITY,
        findings: &[(1, SLEEP_INFINITY)],
    },
    Row {
        text: concat!("tail", " -f log.txt"),
        findings: &[(1, TAIL_F)],
    },
    Row {
        text: concat!("node -e \"set", "Interval(()=>{}, 1000)\""),
        findings: &[(1, SET_INTERVAL)],
    },
    Row {
        text: concat!("set", "Interval( () =>  { }, 50);"),
        findings: &[(1, SET_INTERVAL)],
    },
    Row {
        text: concat!("while", " :; do tail", " -f x; done"),
        findings: &[(1, WHILE_COLON), (1, TAIL_F)],
    },
    Row {
        text: concat!("&[\"config\", \"core.fsmonitor\", \"sleep", " 30\"],"),
        findings: &[(1, FS_MONITOR)],
    },
    Row {
        text: concat!("git config core.fsmonitor 'sleep", " 2'"),
        findings: &[(1, FS_MONITOR)],
    },
    Row {
        text: concat!("trap '' TERM; echo started; sleep", " 2"),
        findings: &[],
    },
    Row {
        text: "i=0; while [ \"$i\" -lt 20 ]; do sleep 0.1; i=$((i + 1)); done",
        findings: &[],
    },
    Row {
        text: concat!("set", "Timeout(() => {}, 10000);"),
        findings: &[],
    },
    Row {
        text: concat!("set", "Interval(tick, 1000);"),
        findings: &[],
    },
    Row {
        text: "enabled = \"yes\"",
        findings: &[],
    },
    Row {
        text: concat!(
            "\"core.fsmonitor\", \"sh -c 'echo $$ > p; exec sleep",
            " 30' sh\""
        ),
        findings: &[],
    },
    Row {
        text: concat!("\"sleep 30\", \"core.fsmonitor", "\""),
        findings: &[],
    },
];

/// Covers: rust-linter/child-command-forms
#[test]
fn child_command_forms() {
    for row in ROWS {
        let expected: Vec<UnboundedChild> = row
            .findings
            .iter()
            .map(|&(line, form)| UnboundedChild {
                file: "t.rs".to_owned(),
                line,
                form: form.to_owned(),
            })
            .collect();
        assert_eq!(
            expected,
            unbounded_children("t.rs", row.text),
            "text {}",
            row.text
        );
    }
}
