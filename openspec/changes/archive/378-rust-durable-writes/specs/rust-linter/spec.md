## ADDED Requirements

### Requirement: Append calls
`append_calls(file, source)` SHALL return every method call in the Rust
source text `source` that opens a file to append, as an `AppendCall {
file, line }` with `file` as given, in source order. It parses `source`
with `syn` and visits every expression, at any depth. An append call is a
method call named `append` with exactly one argument, the literal `true`,
such as `OpenOptions::new().append(true)`. `line` is the 1-based line of
the method's name. Text in a string or a comment is not a call. A source
that does not parse is `ScanError::Parse` naming the file and the line
`syn` reports.

#### Scenario: Append calls in source
- **WHEN** `append_calls` scans the row's source, written with `\n` escapes, as `a.rs`
- **THEN** the result is the row's lines:

| Source | Lines |
|---|---|
| `fn f() { let _ = std::fs::OpenOptions::new().append(true).open("x"); }\n` | 1 |
| `fn f() {\n    let mut o = std::fs::OpenOptions::new();\n    o.append(true);\n}\n` | 3 |
| `fn f() { let _ = std::fs::OpenOptions::new().append(false); }\n` | none |
| `fn f() { let _ = "o.append(true)"; }\n// o.append(true)\n` | none |
| `fn f() { v.append(&mut w); }\n` | none |

### Requirement: Workspace append calls
`workspace_append_calls(root)` SHALL scan the runtime code of every member
of the Cargo workspace at `root` as rust-linter "Workspace Node spawns"
does, with the same errors, and return the `AppendCall` of each file
outside `crates/kernel/storage/src/`, with `file` relative to `root`
written with `/`. The storage kernel owns `append_line`, so its own files
may append.

#### Scenario: Fixture workspace appends
- **WHEN** `workspace_append_calls` scans `crates/kernel/linter/tests/fixtures/appends/`, whose members `crates/kernel/storage` and `crates/other` each hold one append call in `src/lib.rs` at line 5
- **THEN** it returns exactly one call, `crates/other/src/lib.rs` at line 5

### Requirement: Appends go through storage
This repository's runtime code SHALL append to files only through the
storage kernel's `append_line`: `workspace_append_calls` over the
repository's root finds none, so a new direct append fails
`sh scripts/verify-rust.sh`.

#### Scenario: Workspace appends only in storage
- **WHEN** the corpus test runs `workspace_append_calls` on this repository's root
- **THEN** it finds no call, and a failure lists each one as `<file>:<line>`
