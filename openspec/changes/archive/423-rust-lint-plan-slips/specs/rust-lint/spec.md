## ADDED Requirements

### Requirement: Lint own folder scope
`lint` SHALL refuse a task whose `scope` covers a file of the change's own
folder. After the numbered findings of "Lint task rules" for one task file, each
`scope` entry, in order, for which rust-specs `scope_files` gives a path under
`openspec/changes/<folder>/` SHALL give an error on the task file, with no section
and the message `Task in <name> scope entry "<entry>" covers the change's own
folder, which no task may edit; list the files a task reads there under entry`,
the entry trimmed.

#### Scenario: Scope in its own change folder
- **WHEN** `lint` runs with the query `1` on a new scratch copy of the lint fixture project with `openspec/changes/001-clean/tasks/1.md` holding `---\ntitle: T\nverify: cargo test -p delta\nscope:\n`, one line `  - <entry>` per entry of the row, and `---\n- [ ] a\n`
- **THEN** the failure message holds one line `001-clean: error openspec/changes/001-clean/tasks/1.md: Task in 1.md scope entry "<entry>" covers the change's own folder, which no task may edit; list the files a task reads there under entry` for each named entry, in order, after its count line, and a row that names none returns `001-clean: valid\n`:

| Scope entries | Named entries |
|---|---|
| `openspec/changes/001-clean/specs/delta/spec.md` | the entry |
| `./openspec/changes/001-clean/new.json`, which does not exist | the entry |
| `openspec/changes/001-clean/` | the entry |
| `openspec/changes/001-clean/golden/**`, which matches nothing | the entry |
| `openspec/**/proposal.md` | the entry |
| `openspec/changes/001-clean/a`, `crates/delta/src/lib.rs`, `openspec/changes/001-clean/b` | the first and the third |
| `openspec/changes/002-bad-delta/proposal.md` | none |
| `openspec/changes/001-clean-up/x.md` | none |

### Requirement: Lint red verifies
`lint` SHALL warn about a task whose `verify_starts` is `red`, declared or by
default, while every test its verify names already exists. The tests a verify
names are:

1. its named paths, as "Lint verify commands" lists them, that are regular files
   and gated test paths, as "Lint task rules" defines them. A path starting with
   `./` is none, because that is how node's `--import` names a setup file;
2. when its first two tokens are `cargo` and `test`, the file `tests/<name>.rs`
   for the token after each `--test`, in the first folder of a project path whose
   last part is `Cargo.toml` that holds it. When the verify names packages, by the
   token after `-p` or `--package`, only folders whose manifest gives one of those
   names as `package.name` count.

A verify with a missing named path, or with a `--test` that finds no file, names
something still to be made and gives no warning, and so does one that names no
test. Neither does one when an earlier task's scope covers one of its tests.

The warning comes after every warning of "Lint task rules", one per task in that
requirement's task order, on the task file and with no section: `Task in <name>
has verify_starts: red, but every test its verify names already exists (<paths>)
and no earlier task changes one; use verify_starts: green when they pass today`,
the paths joined by `, `, the named paths first and then the cargo tests, each in
command order.

#### Scenario: Red verify that starts green
- **WHEN** `lint` runs with the query `1` in a new scratch git repository whose files are all added to the index: a copy of the lint fixture project, empty files `crates/delta/tests/old.rs`, `crates/delta/tests/two.rs`, `crates/other/tests/shared.rs`, `tests/old.test.ts` and `tests/setup.ts`, and `crates/other/Cargo.toml` naming the package `other-name`. Task 1's scope is `crates/delta/src/lib.rs` and its verify and `verify_starts` are the row's
- **THEN** a row with paths returns `001-clean: warning openspec/changes/001-clean/tasks/1.md: Task in 1.md has verify_starts: red, but every test its verify names already exists (<paths>) and no earlier task changes one; use verify_starts: green when they pass today\n001-clean: valid\n`, and the text of a row without paths does not hold `has verify_starts: red`:

| Verify | `verify_starts` | Paths |
|---|---|---|
| `cargo test -p delta --test old` | `red` | `crates/delta/tests/old.rs` |
| `cargo test --package delta --test old` | not given | `crates/delta/tests/old.rs` |
| `cargo test -p delta -p other-name --test old --test shared` | not given | `crates/delta/tests/old.rs, crates/other/tests/shared.rs` |
| `cargo test --test shared` | not given | `crates/other/tests/shared.rs` |
| `node --test tests/old.test.ts` | not given | `tests/old.test.ts` |
| `node --import ./tests/setup.ts --test tests/old.test.ts` | not given | `tests/old.test.ts` |
| `cargo test -p delta --test old` | `green` | none |
| `cargo test -p delta --test old` | `any` | none |
| `cargo test -p delta --test old --test new` | not given | none |
| `cargo test -p delta --test shared` | not given | none |
| `cargo test -p gone --test old` | not given | none |
| `cargo test -p delta` | not given | none |
| `cargo clippy -p delta --test old` | not given | none |
| `sh crates/delta/src/lib.rs` | not given | none |
| `node --test tests/` | not given | none |
| `cargo` | not given | none |

#### Scenario: Red verify after another task
- **WHEN** `lint` runs as in "Red verify that starts green", where task 1 has the verify `cargo test -p delta` and `tests.modify: true`, and task 2 has the scope `crates/delta/Cargo.toml` and the verify `cargo test -p delta --test old --test two`
- **THEN** the text warns about `Task in 2.md` when task 1's scope is `crates/delta/src/lib.rs` and not when it is `crates/delta/tests/two.rs`; and with task 1 alone, its scope `tests/new.test.ts` and its verify `node --test tests/old.test.ts tests/new.test.ts`, the output is `001-clean: valid\n`
