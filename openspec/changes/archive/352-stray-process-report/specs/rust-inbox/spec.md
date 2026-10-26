## ADDED Requirements

### Requirement: Stray processes item
The inbox SHALL list one needs-you item, after every other, while
rust-harnesses `stray_check` finds strays: its rules built as rust-doctor
"Doctor stray processes" builds them, with the change folders the inbox
lists. `InboxFeature::with_proc_root(path)` reads that folder in place of
`/proc`. The item's line is `  strays: <n> stray process — osq doctor`,
with `processes` for more than one. In `--json` it is the object
`{"kind":"stray-processes","change":null,"task":null,"command":"osq doctor","strayProcesses":{"count":<n>}}`.
When `stray_check` is `NotRun` or finds none, there is no item.

#### Scenario: Inbox stray item
- **WHEN** the inbox runs on a scratch project with no change, `staleLockSeconds` 1 and its worktree root set to `/w`, with a fake proc folder holding the row's processes, each with ppid 1 and age 9000
- **THEN** its text is the row's, written with `\n` escapes, and with `--json` its `needsYou` array is the row's:

| Processes | Text | needsYou |
|---|---|---|
| none | `Inbox empty.` | `[]` |
| pid 9, cwd `/w/1`, command `sleep 9` | `Needs you\n  strays: 1 stray process — osq doctor\nRunning\n  (none)\nLanded since last look\n  (none)` | one `stray-processes` item with count 1 |
| pid 9, cwd `/w/1`, and pid 12, cwd `/w/2` | `Needs you\n  strays: 2 stray processes — osq doctor\nRunning\n  (none)\nLanded since last look\n  (none)` | one `stray-processes` item with count 2 |
| no `uptime` file | `Inbox empty.` | `[]` |
