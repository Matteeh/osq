//! The sixteen history tables a query may read, in documented order.

/// One history table's name and columns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HistoryTable {
    /// The table's name.
    pub name: &'static str,
    /// The table's columns, in table order.
    pub columns: &'static [&'static str],
}

/// The documented tables, in TypeScript's `HISTORY_TABLES` order.
///
/// Implements: rust-storage/history-tables
pub const HISTORY_TABLES: &[HistoryTable] = &[
    HistoryTable {
        name: "changes",
        columns: &[
            "id",
            "folder",
            "title",
            "archived_on",
            "goal",
            "tasks",
            "attempts",
            "halts",
            "elapsed_seconds",
            "cost",
            "planner",
        ],
    },
    HistoryTable {
        name: "requirements",
        columns: &[
            "change",
            "capability",
            "kind",
            "requirement",
            "renamed_from",
        ],
    },
    HistoryTable {
        name: "tasks",
        columns: &["change", "task", "title", "attempts", "done"],
    },
    HistoryTable {
        name: "dead_attempts",
        columns: &["change", "task", "reason"],
    },
    HistoryTable {
        name: "disclosures",
        columns: &["change", "task", "section", "text"],
    },
    HistoryTable {
        name: "notices",
        columns: &["change", "notice", "severity", "opened", "outcome"],
    },
    HistoryTable {
        name: "validator_runs",
        columns: &[
            "change",
            "run",
            "outcome",
            "harness",
            "model",
            "duration",
            "exit_code",
            "scenarios",
            "findings",
            "reason",
            "output",
        ],
    },
    HistoryTable {
        name: "validator_findings",
        columns: &[
            "id",
            "change",
            "run",
            "finding",
            "capability",
            "requirement",
            "scenario",
            "problem",
            "detail",
            "label",
        ],
    },
    HistoryTable {
        name: "focused_runs",
        columns: &[
            "change",
            "task",
            "run",
            "outcome",
            "exit_code",
            "duration",
            "timed_out",
            "scenarios",
            "files",
        ],
    },
    HistoryTable {
        name: "mutation_picks",
        columns: &[
            "change",
            "task",
            "pick",
            "file",
            "function",
            "outcome",
            "reason",
            "killed",
            "survived",
            "invalid",
            "duration",
            "scenarios",
        ],
    },
    HistoryTable {
        name: "mutation_survivors",
        columns: &[
            "id",
            "change",
            "task",
            "pick",
            "file",
            "function",
            "line",
            "column",
            "mutator",
            "replacement",
            "label",
        ],
    },
    HistoryTable {
        name: "link_findings",
        columns: &["id", "change", "severity", "file", "message", "label"],
    },
    HistoryTable {
        name: "task_outcomes",
        columns: &[
            "change",
            "task",
            "capability",
            "scope_globs",
            "scope_files",
            "verify_kind",
            "tests_modify",
            "verify_starts",
            "shares_scope",
            "position",
            "attempts",
            "first_attempt",
            "dead_reason",
            "files_touched",
        ],
    },
    HistoryTable {
        name: "pauses",
        columns: &["change", "task", "paused_at", "until", "source"],
    },
    HistoryTable {
        name: "recertifications",
        columns: &[
            "change",
            "task",
            "recertified_at",
            "outcome",
            "automatic",
            "path",
            "credited_to",
            "source",
        ],
    },
    HistoryTable {
        name: "manual_edits",
        columns: &["kept_at", "record", "comment", "paths", "capabilities"],
    },
];
