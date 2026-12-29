## MODIFIED Requirements

### Requirement: State names
`state_names(file: &str, source: &str) -> Result<Vec<StateName>, ScanError>`
in `osq-kernel-linter` SHALL give a `StateName { file, line }` for each string
literal of the Rust source `source` that names osq's state, in source order,
with `file` as given and the 1-based line the literal starts on. It reads the
source's tokens at any depth, so literals inside macros count, and leaves
comments, doc comments and attributes out.

A literal names osq's state when one of its words is `.run`, `.jsonl`,
`change.jsonl`, `plan.jsonl`, `planner.jsonl` or `validator.jsonl`, or the name
of a file only osq's state has: `archive-specs.json`, `archive-tried`,
`autopilot-stop.md`, `delivery.lock`, `paused.md`, `plan-run.json` or
`stacked-on`. So code that builds the folder's name from pieces is still found by
the file it reads. A word is a run of ASCII letters, digits, `.`, `_` and `-`. A source that is not Rust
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
| `fn f() { p.join(format!(".{}", "run")).join("archive-tried"); }\n` | 1 |
| `fn f() {\n    g("archive-specs.json", "autopilot-stop.md");\n    g("delivery.lock", "paused.md");\n    g("plan-run.json", "stacked-on");\n}\n` | 2, 2, 3, 3, 4, 4 |
| `fn f() { g("archive-stopped", "paused"); }\n` | none |

#### Scenario: State names in broken source
- **WHEN** `state_names` scans `fn f() {\n    "open\n` as `a.rs`
- **THEN** it gives a `ScanError::Parse` whose path is `a.rs`
