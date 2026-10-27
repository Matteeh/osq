## ADDED Requirements

### Requirement: Done marker write
`write_done_marker(folder: &Path, task: &str, current: &ScopeHash, now:
&str) -> Result<(), DoneMarkerError>` in `osq-kernel-storage`, exported from
the crate root, SHALL write `<folder>/.run/done/<task>`, creating its folder,
with the scope a passing task leaves, as TypeScript's `buildDoneMetadata`
records it: `---\n`, then the frontmatter keys `scope_resolver` (`2`),
`scope_hash` (`current.hash`), `exit_code` (`0`) and `scope_files` (each of
`current.files` in order, its path to its hash or `null`), written as
"Done marker refresh" writes its keys, then `---\n`, `now` and a newline.
A write that fails SHALL give the `cannot write <path>: <io error>`
display.

#### Scenario: Written marker reads back
- **WHEN** a test writes a file `a.txt` holding `a\n` in a scratch project, takes `task_scope_hash` of the project with the scope `a.txt` and `gone.txt`, and calls `write_done_marker` on the folder `<scratch>/change` with the task `1`, that hash and the time `2026-01-01T00:00:00.000Z`
- **THEN** `<scratch>/change/.run/done/1` starts with `---\nscope_resolver: 2\n` and ends with `---\n2026-01-01T00:00:00.000Z\n`, and `read_done_scope` of the folder and task `1` gives the hash's `hash` as `scope_hash` and the `scope_files` `a.txt` to the hash's hash of `a.txt` and `gone.txt` to `None`
