## ADDED Requirements

### Requirement: State names
`state_names(file: &str, source: &str) -> Result<Vec<StateName>, ScanError>`
in `osq-kernel-linter` SHALL give a `StateName { file, line }` for each string
literal of the Rust source `source` that names osq's state, in source order,
with `file` as given and the 1-based line the literal starts on. It reads the
source's tokens at any depth, so literals inside macros count, and leaves
comments, doc comments and attributes out.

A literal names osq's state when one of its words is `.run`, `.jsonl`,
`change.jsonl`, `plan.jsonl`, `planner.jsonl` or `validator.jsonl`. A word is a
run of ASCII letters, digits, `.`, `_` and `-`. A source that is not Rust
tokens SHALL be a `ScanError::Parse` naming the file.

#### Scenario: State names in source
- **WHEN** `state_names` scans the row's source, written with `\n` escapes, as `a.rs`
- **THEN** the result is the row's lines:

| Source | Lines |
|---|---|
| `fn f() { p.join(".run"); }\n` | 1 |
| `fn f() {\n    p.join(".run/approved");\n}\n` | 2 |
| `fn f() { format!("{archive}/.run/base"); }\n` | 1 |
| ``const A: &str = r"see `.run/events`";\n`` | 1 |
| `fn f() {\n    p.join("change.jsonl");\n    p.join("plan.jsonl");\n}\n` | 2, 3 |
| `fn f() { p.join(format!("{task}.jsonl")); }\n` | 1 |
| `fn f() { g("planner.jsonl", "validator.jsonl"); }\n` | 1, 1 |
| `fn f() { p.join("osq-trees.jsonl"); }\n` | none |
| `fn f() { p.join("task.run"); wake.run(1); }\n` | none |
| ``/// Reads `.run/approved`.\nfn f() {} // .run\n`` | none |
| `#![doc = ".run"]\n#[path = ".run/a.rs"]\nmod a;\n` | none |
| `const A: [&str; 1] = [".run"];\n` | 1 |
| `fn f() { vec![".run"]; }\n` | 1 |

#### Scenario: State names in broken source
- **WHEN** `state_names` scans `fn f() {\n    "open\n` as `a.rs`
- **THEN** it gives a `ScanError::Parse` whose path is `a.rs`

### Requirement: Workspace state names
`workspace_state_names(root: &Path) -> Result<Vec<StateName>, ScanError>`
SHALL scan the runtime code of every member of the Cargo workspace at `root`
as rust-linter "Workspace Node spawns" does, with the same errors, and give
the `StateName`s of each file outside `crates/kernel/storage/src/`, with
`file` relative to `root` written with `/`.

#### Scenario: Fixture workspace state names
- **WHEN** `workspace_state_names` scans `crates/kernel/linter/tests/fixtures/state-names/`, whose member `crates/kernel/storage` names state in `src/lib.rs`, and whose member `crates/other` names it in `src/lib.rs` at lines 4 and 6, in `src/deep/marker.rs` at line 4 and in a file under `tests/`
- **THEN** it gives exactly `crates/other/src/deep/marker.rs` at line 4 and `crates/other/src/lib.rs` at lines 4 and 6, in that order

### Requirement: State name growth
`state_name_growth(names: &[StateName], accepted: &[(&str, usize)]) ->
Vec<StateNameGrowth>` SHALL count the files with a state name per crate, a
crate being the part of the file's path before `/src/`, and give one
`StateNameGrowth { member, files, accepted }` for each crate with more such
files than `accepted` lists for it, 0 for a crate it does not list. The result
is in byte order of the crates, and `files` in byte order of the files. Fewer
files than listed SHALL be no finding. Its display SHALL be
`<member>: <n> files name osq's state and <accepted> may; reach it through
osq-kernel-storage: <files>` on one line, the files joined with `, `.

#### Scenario: Growth per crate
- **WHEN** `state_name_growth` gets names in `crates/a/src/lib.rs`, twice in `crates/b/src/one.rs` and in `crates/b/src/two.rs`, with the row's accepted numbers
- **THEN** it gives the row's findings, where `<a>` is displayed as `crates/a: 1 files name osq's state and 0 may; reach it through osq-kernel-storage: crates/a/src/lib.rs` and `<b>` as `crates/b: 2 files name osq's state and 1 may; reach it through osq-kernel-storage: crates/b/src/one.rs, crates/b/src/two.rs`:

| Accepted | Findings |
|---|---|
| `crates/a` 1, `crates/b` 2 | none |
| `crates/a` 5, `crates/b` 2, `crates/c` 1 | none |
| `crates/a` 1, `crates/b` 1 | `<b>` |
| `crates/b` 1 | `<a>`, `<b>` |

### Requirement: State stays behind storage
No crate of this repository SHALL name osq's state in more files than the
linter kernel's `ACCEPTED_STATE_NAMES` lists for it, so new code reaches osq's
state only through the storage kernel (ADR 034 section 4). That list is the
only place the accepted numbers are kept. A change SHALL only ever lower a
number or remove a crate from it. The lint feature is not listed, so it has
none.

#### Scenario: Workspace state names never grow
- **WHEN** the corpus test runs `state_name_growth` on this repository's `workspace_state_names` with `ACCEPTED_STATE_NAMES`
- **THEN** it gives nothing, and a failure lists each finding's display on its own line
