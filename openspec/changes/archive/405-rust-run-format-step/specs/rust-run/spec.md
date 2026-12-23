## ADDED Requirements

### Requirement: Format step
After "Run scope audit" passes and before "Dependency gate" and "Run
verdict", `run` SHALL format the task's changed scoped files with the
command of the language that owns each, as TypeScript's `runFormatFiles`
in `src/watcher/format-files.ts` formats them with one command, so a
formatter never touches a file of another language (ADR 017):

1. The files are the paths of the audit's changes that were added or
   modified, not deleted, that are files in the task's working tree, and
   that rust-core `scope_covers_path` gives true for with the task's
   `scope`, sorted, written with `/`.
2. Each file's language is rust-core `language_of` of the file with the
   manifests found on disk: for each folder from the file's folder up to
   the working tree's root, the file of each name a `Language`'s
   `manifests()` lists that exists there. A file belongs to its language
   only when that language's `extensions()` hold its extension, so a
   manifest or lock file is never formatted.
3. For each language in `Language::ALL` order that owns at least one file
   and whose rust-config `format.command` is set, `run` SHALL run that
   command once, with every `{files}` replaced by that language's files,
   each in single quotes, joined by single spaces, in the task's working
   tree's root, as the task's own verify runs: through rust-harnesses
   `run_verify_recorded`, with the verify role's environment, the record
   `.run/running/<task>.format.process.json` in the change folder, the
   config's `timeouts.verify_timeout` and `timeouts.harness_kill_grace`.
4. After each run it SHALL append one `format_ran` event to the change
   folder's `.run/events/<task>.jsonl` with the run command, that
   language's files, the exit code, the whole seconds the run took as
   `duration`, whether it timed out, and the output's tail as
   `tail_verify_output` keeps it with the config's limits, left out when
   it is empty.

A file no language owns, or whose language has no command, is left alone,
and no command runs when no file has one. A run that fails, times out or
cannot start never changes the task's outcome: a run that cannot start
writes no event, and the verify that follows decides the task. Each
tool's own ignore settings hold, since osq only names the files.

#### Scenario: Files formatted by their language
- **WHEN** a test runs task 1 on a change whose task scope is `**`, in a project holding `package.json` and `crates/x/Cargo.toml`, whose `osq.toml` sets `[format]` `typescript` and `rust` to a fake formatter that appends the line `<language> formatted` to each file it is given, and whose fake pi writes the row's files
- **THEN** the run is done, and each file holds the row's last line:

| File | Last line |
|---|---|
| `src/a.ts` | `typescript formatted` |
| `crates/x/src/lib.rs` | `rust formatted` |
| `crates/x/tests/fixtures/golden.ts` | as the fake pi wrote it |
| `notes.md` | as the fake pi wrote it |

#### Scenario: Format events
- **WHEN** a test runs the task of "Files formatted by their language"
- **THEN** `.run/events/1.jsonl` holds two `format_ran` events, in this order: one whose files are `src/a.ts` and whose command is the `typescript` command with `{files}` replaced by `'src/a.ts'`, then one whose files are `crates/x/src/lib.rs` and whose command is the `rust` command with `{files}` replaced by `'crates/x/src/lib.rs'`, each with exit code 0 and not timed out

#### Scenario: Files the format step leaves alone
- **WHEN** a test runs task 1 as in "Files formatted by their language" with the row's change
- **THEN** the run is done, and the row's outcome holds:

| Change | Outcome |
|---|---|
| no `[format]` table | no file is changed after the fake pi, and no `format_ran` event is written |
| `[format]` sets only `rust` | `src/a.ts` is as the fake pi wrote it, and one `format_ran` event is written, for `crates/x/src/lib.rs` |
| the fake pi also adds the line `# x` to `crates/x/Cargo.toml` | the `rust` event's files are `crates/x/src/lib.rs` only, and `crates/x/Cargo.toml` ends with `# x` |
| the fake pi deletes the committed `crates/x/src/old.rs` and writes nothing else | no `format_ran` event is written |

#### Scenario: A failing formatter does not decide the task
- **WHEN** a test runs task 1 as in "Files formatted by their language" with `[format]` `rust` set to `sh -c 'exit 3' {files}`
- **THEN** the run is done, and its `format_ran` event for `crates/x/src/lib.rs` has exit code 3
