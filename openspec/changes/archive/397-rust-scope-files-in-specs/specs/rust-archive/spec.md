## MODIFIED Requirements

### Requirement: Missing verify paths
Before it runs a command of "Archive verify", `archive` SHALL list the
paths the command names that the tree's root does not hold, as TypeScript's
`missingNamedPaths` does and rust-run "Pre-spawn verify" describes: the
command is split at whitespace outside single or double quotes, the quote
characters dropped; a token names a path when it holds `/` or `\`, does not
start with `-` or `/`, holds no `=` and starts with no URL scheme; a named
path holding `*` or `?` is present when rust-specs `scope_files` gives a
regular file for it, any other when it exists under the root; each missing
path is listed once, in command order.

When the list is not empty, `archive` SHALL not run the command and SHALL
write no verify record for it. It stops the archive as a red run does, with
the regression reason `verify_path_missing`: the `regressed` event holds
`task`, `command`, `reason` and `missing_paths`, and no exit code or
duration, and `archive` fails with
`<folder>: <what> names missing paths: <paths>`, `<what>` as "Archive
verify" names it and `<paths>` joined with a comma and a space. The marker
holds these lines, each followed by a newline:

- `---`
- `reason: verify_path_missing`
- `command: ` and the command as a JSON string
- `---`
- `Archive-time task <id> verification not run; verify names paths that do not exist:`, with `change-level` in place of `task <id>` for the target `change`
- `- <path>` for each missing path

#### Scenario: Command that names a missing path
- **WHEN** a test sets the row's command in a fresh scratch copy of `tests/fixtures/project`, where `tests/a.txt` is a file it writes and no `gone` folder exists, seals the change again, and runs `archive` with the argument `007`
- **THEN** the result is the row's:

| Command set | Result |
|---|---|
| task 2's verify `node verify.cjs gone/b.txt tests/a.txt "gone/c d.txt" gone/b.txt` | `Failed` error displayed `archive failed: 007-sample: verify of task 2 names missing paths: gone/b.txt, gone/c d.txt` |
| the proposal's verify `node verify.cjs gone/*.txt` | `Failed` error displayed `archive failed: 007-sample: change verify names missing paths: gone/*.txt` |
| the proposal's `check` `node verify.cjs gone/b.txt` | `Failed` error displayed `archive failed: 007-sample: check names missing paths: gone/b.txt` |
| task 2's verify `node verify.cjs tests/*.txt -x/gone a=gone/b /gone/b https://gone/b` | `Output` `openspec/changes/archive/007-sample` |

In the first row, the change's `.run/regressed/2.md` holds `---\nreason: verify_path_missing\ncommand: "node verify.cjs gone/b.txt tests/a.txt \"gone/c d.txt\" gone/b.txt"\n---\nArchive-time task 2 verification not run; verify names paths that do not exist:\n- gone/b.txt\n- gone/c d.txt\n`, the last line of `.run/events/2.jsonl` is a `regressed` event whose `task` is `2`, whose `reason` is `verify_path_missing`, whose `missingPaths` are `gone/b.txt` and `gone/c d.txt`, whose `command` is the row's and which has no `exitCode` and no `duration`, that file holds no `verify_ran` event for the row's command, and the change folder holds no `.run/logs/2-1.log`. In the second and third rows the marker is `.run/regressed/change.md` and its fifth line is `Archive-time change-level verification not run; verify names paths that do not exist:`. In each `Failed` row `openspec/changes/007-sample` is still a folder holding no `.run/archive-specs.json`, the copy has no `openspec/changes/archive`, and every file and folder under the copy's `openspec/specs` is the fixture's, byte for byte.
