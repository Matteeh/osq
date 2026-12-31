# rust-storage

## MODIFIED Requirements

### Requirement: Durable write
`write_durable(path: &Path, bytes: &[u8]) -> std::io::Result<()>` in
`osq-kernel-storage` SHALL replace the file at `path` with `bytes` so that a
crash leaves either the old file or the new one, as ADR 030 says. It writes
`bytes` to `.<file name>.<pid>-<n>.tmp` in the same folder, with this
process's id and a number no other write of the process uses, calls
`sync_all` on it, renames it over `path`, and on Unix opens the folder and
calls `sync_all` on it. So two writers of one file, in one process or two,
never take each other's bytes, and the last one to rename wins. It creates no folder. When a step fails it returns that error, and
removes the temporary file when the rename did not happen.

#### Scenario: Durable writes
- **WHEN** `write_durable` writes `new\n` to the row's path in a new folder under `CARGO_TARGET_TMPDIR`
- **THEN** it gives the row's result, and the folder holds no name that ends in `.tmp` afterwards:

| Path | Before | Result |
|---|---|---|
| `cursor` in the folder | no file | `Ok`, and `cursor` holds `new\n` |
| `cursor` in the folder | `cursor` holding `old\n` | `Ok`, and `cursor` holds `new\n` |
| `missing/cursor` in the folder | no `missing` folder | an `Err` of kind `NotFound`, and no `missing` folder |
| `cursor` in the folder | `cursor` is a folder | an `Err`, and `cursor` is still a folder |

#### Scenario: Two writers of one file
- **WHEN** four threads each write a text of their own to the same path 50 times at once
- **THEN** no write fails, the file holds one of the four texts whole, and the folder holds no name that ends in `.tmp`

## ADDED Requirements

### Requirement: Planner talk
`read_planner_talk(folder: &Path) -> Vec<TalkMessage>` in
`osq-kernel-storage` SHALL give what a person and the planner said about a
change's plan, oldest first, from the change folder's
`.run/events/planner.jsonl`. Each `plan_asked` event with notes is a message
from the person. The last `text` event before the next `plan_asked` event, or
before the end, is a message from the planner; the texts before it are the
planner thinking aloud and are left out. A line that does not read is passed
over, and a missing file gives no message.

`TalkMessage` SHALL hold `from: Speaker`, `text: String` as written and
`at: String`, the event's time. `Speaker` is an enum of `Person` and
`Planner`. Both SHALL be public and exported from the crate root.

#### Scenario: Messages of a planner stream
- **WHEN** `read_planner_talk` reads a folder without a stream, and then one whose stream holds, a minute apart, the text `From before`, a `plan_asked` with `Make it small`, the text `Reading` with a tool event and a damaged line, the text `Done`, a `plan_asked` without notes and a `plan_asked` with `Why?`
- **THEN** the first gives nothing, and the second gives the planner's `From before`, the person's `Make it small`, the planner's `Done` and the person's `Why?`, each with the time of its event
