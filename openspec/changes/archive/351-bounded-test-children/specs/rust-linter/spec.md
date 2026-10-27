## ADDED Requirements

### Requirement: Unbounded test children
`unbounded_children(file, text)` SHALL return every line of `text` that
holds a child command which never ends on its own, as an
`UnboundedChild { file, line, form }` with `file` as given, `line`
1-based, in line order and, within a line, in the order of the forms
below. The forms, each given by its `form` text, are:

1. `while :`, when the line contains `while :`;
2. `while true`, when the line contains `while true`;
3. `sleep infinity`, when the line contains `sleep infinity`;
4. `tail -f`, when the line contains `tail -f`;
5. `setInterval(() => {})`, when the line with every whitespace character
   removed contains `setInterval(()=>{}`.

The scan reads text only; it does not parse the file, so it reads Rust,
shell and JavaScript alike.

#### Scenario: Child command forms
- **WHEN** `unbounded_children` reads the row's text, written with `\n` escapes, as `t.rs`
- **THEN** it returns the row's findings, each as line and form:

| Text | Findings |
|---|---|
| `"trap '' TERM; while :; do :; done"` | line 1, `while :` |
| `a\nwhile true; do sleep 1; done\n` | line 2, `while true` |
| `sleep infinity` | line 1, `sleep infinity` |
| `tail -f log.txt` | line 1, `tail -f` |
| `node -e "setInterval(()=>{}, 1000)"` | line 1, `setInterval(() => {})` |
| `setInterval( () =>  { }, 50);` | line 1, `setInterval(() => {})` |
| `while :; do tail -f x; done` | line 1, `while :`, then line 1, `tail -f` |
| `"trap '' TERM; echo started; sleep 2"` | none |
| `i=0; while [ "$i" -lt 20 ]; do sleep 0.1; i=$((i + 1)); done` | none |
| `setTimeout(() => {}, 10000);` | none |
| `setInterval(tick, 1000);` | none |
| `enabled = "yes"` | none |

### Requirement: Workspace test children
`workspace_unbounded_children(root)` SHALL scan the test files of every
member of the Cargo workspace at `root`, members read and ordered as
`workspace_node_spawns` reads them: each file under the member's `tests/`
folder, at any depth, in byte order of their paths, whose name ends in
`.rs`, `.sh`, `.js`, `.mjs`, `.cjs` or `.ts`, or holds no `.`. Each file is
read as UTF-8 with invalid bytes replaced. It returns the `UnboundedChild`
of each, with `file` the path relative to `root` written with `/`. A
manifest without a members array is `ScanError::Manifest`, and a file that
cannot be read is `ScanError::Read` naming it.

#### Scenario: Test children across a workspace
- **WHEN** `workspace_unbounded_children` scans a temporary folder whose `Cargo.toml` is `[workspace]\nmembers = ["crates/b", "crates/a"]\n`, with `crates/a/tests/t.rs` holding `"sleep infinity"\n`, `crates/a/tests/fixtures/data.json` holding `"tail -f x"\n`, `crates/a/src/lib.rs` holding `// while :\n`, `crates/b/tests/fixtures/bin/fake` holding `#!/bin/sh\nwhile true; do :; done\n`, and `crates/b/tests/ok.rs` holding `"sleep 2"\n`
- **THEN** it returns, in this order, `crates/b/tests/fixtures/bin/fake` line 2 `while true`, then `crates/a/tests/t.rs` line 1 `sleep infinity`

### Requirement: Test children end on their own
No test file of this repository's Rust workspace SHALL start a child that
never ends on its own: a test that needs a child to outlive a signal uses
one that still ends within seconds, such as `sleep 2` or a counted loop. A
corpus test runs `workspace_unbounded_children` on the repository root and
fails, naming each `<file>:<line>: <form>`, so `sh scripts/verify-rust.sh`
blocks a change that adds one. Its fast counterparts are "Child command
forms" and "Test children across a workspace"; their own test files build
each form from two string pieces so they hold none of the forms.

#### Scenario: Workspace test children end
- **WHEN** `workspace_unbounded_children` scans this repository's root
- **THEN** it returns no finding
