## ADDED Requirements

### Requirement: History tables
`HISTORY_TABLES` in `osq-kernel-storage` SHALL be the list of tables a query
may read: sixteen `HistoryTable` values, each a `name` and its `columns`, in
the order of TypeScript's `HISTORY_TABLES` in
`src/core/report/query-tables.ts`, with the columns "Read model tables"
creates.

#### Scenario: History table list
- **WHEN** a test reads `HISTORY_TABLES`, and runs `SELECT * FROM <name>` with `query_history` for each
- **THEN** the names are `changes`, `requirements`, `tasks`, `dead_attempts`, `disclosures`, `notices`, `validator_runs`, `validator_findings`, `focused_runs`, `mutation_picks`, `mutation_survivors`, `link_findings`, `task_outcomes`, `pauses`, `recertifications` and `manual_edits`, in that order, and each query's columns equal the table's

### Requirement: History query
`query_history(root: &Path, select: &str) -> Result<HistoryRows,
HistoryQueryError>` SHALL be the one way to run a select over a project's
history. It checks the select as "History query refusals" says, creates
`<root>/.osq/` and writes `<root>/.osq/.gitignore` holding `*` and a newline
when that file is missing, builds the read model at
`<root>/.osq/read-model.sqlite`, and runs the select on it.

`HistoryRows` SHALL hold the `columns` as the select names them and the
`rows`, each with one `HistoryValue` per column: `Null`, `Integer(i64)`,
`Real(f64)`, `Text(String)`, with bytes that are not UTF-8 replaced, or
`Blob(Vec<u8>)`. No type of SQLite SHALL be part of it. A folder, a read
model or a row that cannot be read or written SHALL be
`HistoryQueryError::Failed` with the cause's text. Both errors display as
their text.

#### Scenario: History query values
- **WHEN** `query_history` runs `SELECT id, title, NULL AS n, 7 AS i, 1.5 AS r, x'0102' AS b, CAST(x'ff61' AS TEXT) AS t FROM changes; `, with its trailing space, on a scratch project whose one archived change `001-first` is titled `First`, and then `SELECT id FROM changes WHERE id = 'x'`
- **THEN** the first gives those seven columns and one row of the texts `001` and `First`, `Null`, `Integer(7)`, `Real(1.5)`, `Blob` of the bytes 1 and 2, and the text of U+FFFD and `a`; the second gives the column `id` and no rows

#### Scenario: History query cache
- **WHEN** `query_history` runs on a scratch project with no `.osq` folder, and again after its `.osq/.gitignore` was changed to `keep` and a newline
- **THEN** the first run leaves `.osq/read-model.sqlite` and a `.gitignore` holding `*` and a newline, and the second leaves the changed file as it is

#### Scenario: Failed history queries
- **WHEN** `query_history` runs `SELECT abs(-9223372036854775808)`, and a select on a project where `.osq` is a file
- **THEN** the first is `Failed` with `integer overflow`, and the second is `Failed`

### Requirement: History query refusals
Before it writes a file, `query_history` SHALL prepare the first statement of
the select on an in-memory database holding only `HISTORY_TABLES`, under an
authorizer that allows a select, a function, a recursive common table
expression and a read of one of those tables, and denies every other action,
remembering the first one. It SHALL prepare under the same authorizer on the
read model. What cannot be prepared SHALL be `HistoryQueryError::Refused`
with the first denial's cause, or SQLite's message when nothing was denied. A
select that, without trailing whitespace and then at most one `;`, is longer
than its prepared statement trimmed the same way holds a second statement and
is refused too.

#### Scenario: Refused history queries
- **WHEN** `query_history` runs the row's select on a scratch project
- **THEN** it is `Refused` with the row's cause, and the project has no `.osq` folder:

| Select | Cause |
|---|---|
| `INSERT INTO changes (id) VALUES ('9')` | `the statement would write to the database` |
| `UPDATE tasks SET done = 1` | `the statement would write to the database` |
| `DELETE FROM changes` | `the statement would write to the database` |
| `DROP TABLE changes` | `the statement would write to the database` |
| `PRAGMA table_info(changes)` | `the statement would run a pragma` |
| `ATTACH DATABASE 'other.db' AS other` | `the statement would attach a database` |
| `DETACH DATABASE other` | `the statement would attach a database` |
| `SELECT name FROM sqlite_master` | `the statement would read a table osq does not expose (sqlite_master)` |
| `BEGIN` | `the statement is not a read-only SELECT over the history tables` |
| `SELECT 1; SELECT 2` | `the input holds a second statement after the first` |
| `SELECT 1;;` | `the input holds a second statement after the first` |
| `;` | `The SQL query contains no statements.` |
| `SELECT nope FROM changes` | `no such column: nope` |

### Requirement: SQLite only in storage
No crate of the workspace but `osq-kernel-storage` SHALL depend directly on
`rusqlite`, dev and build dependencies included, as ADR 034 section 1 says,
so another database changes that crate alone. A corpus test SHALL check it
with rust-linter "Direct dependents".

#### Scenario: Only storage depends on rusqlite
- **WHEN** the corpus test runs `workspace_direct_dependents` on this repository for `rusqlite`
- **THEN** it gives `osq-kernel-storage` alone
