## MODIFIED Requirements

### Requirement: Event delivery
For each delivered change, delivery SHALL take the change's lock, as
rust-loop "Delivery lock" says, then for each feature with a non-empty
`reacts_to`, in the order given, and each file of the change's
`.run/events/` whose name ends in `.jsonl`, in byte order of the names:

1. take the file's offset from the feature's cursor, or 0;
2. pass over the file when its size equals the offset, and give a failure
   `event file <name> is shorter than its cursor` when it is smaller, or
   `cursor of <name> is not at a line start` when the offset is above 0
   and the byte before it is not `\n`, delivering nothing more from that
   file;
3. read the bytes from the offset and take only up to the last `\n`; a
   last line with no `\n` is left for a later delivery;
4. for each complete line in order: pass over a line that rust-core
   `parse_event_line` refuses, adding the warning
   `<feature> passed over byte <offset> of <name> in <change>: <error>`,
   where `<offset>` is the line's first byte and `<error>` the
   `EventError`'s display; pass over a line whose event's kind the feature
   does not list, with no warning; otherwise call `react` with a
   `Reaction` of the root, the change
   folder and the envelope. On `Ok`, move the offset past the line and
   write the cursor. On `Err`, give a failure and stop delivering to this
   feature for this change, leaving the offset before the line;
5. at the end of the file, write the cursor when its offset moved.

Delivery makes one pass: an event a reaction appends is delivered by a
later call. A failure for one feature or change does not stop delivery to
the others.

A reaction may move its change folder away, as archive's does. After each
`react` returns, `Ok` or `Err`, when the change folder is no longer a
directory, delivery to that change SHALL end for every feature: it writes
no cursor, calls no further `react` for that change, and gives no failure
beyond the one a failing `react` gave. It SHALL never create the change
folder again.

#### Scenario: Delivery cases
- **WHEN** a test runs delivery for a feature `seen`, reacting to `rejected` and recording each event it is called with, on a scratch active change `001-a` whose `.run/events/` holds the row's files, where `R<n>` is a complete `rejected` line whose reason is `<n>` followed by `\n`
- **THEN** `seen` is called with the row's reasons in order, and the row's outcome holds:

| Files and cursor | Reasons | Outcome |
|---|---|---|
| `change.jsonl` holding `R1`, `R2`; no cursor | `1`, `2` | the cursor holds the file's size for `change.jsonl` |
| the same, then delivery runs again | `1`, `2` once in all | the second run calls nothing |
| `change.jsonl` holding `R1` and `R2` without its `\n` | `1` | the cursor holds the length of `R1`; after `\n` is appended, a second run gives `2` |
| `change.jsonl` holding `not json\n`, a `dead` line, `R3` | `3` | no failure, and the one warning `seen passed over byte 0 of change.jsonl in 001-a: line is not one JSON object` |
| `change.jsonl` holding `R1`, `R2`; the cursor set back to 0 after a first run | `1`, `2`, `1`, `2` | at least once: the rewound cursor delivers again |
| `1.jsonl` holding `R4`, `change.jsonl` holding `R5` | `4`, `5` | files in byte order of their names |
| `change.jsonl` holding `R1`; the cursor holds 999 for it | none | one failure whose message is `event file change.jsonl is shorter than its cursor` |
| `change.jsonl` holding `R1`, `R2`; the cursor holds 3 for it | none | one failure whose message is `cursor of change.jsonl is not at a line start`, and the cursor still holds 3 |

#### Scenario: One pass
- **WHEN** a feature reacting to `rejected` appends a `rejected` line to the change's `change.jsonl` each time it is called, and delivery runs once on a change holding one `rejected` line
- **THEN** the feature is called once, and a second delivery calls it once more

#### Scenario: Reaction moves the change
- **WHEN** delivery runs with a feature `mover` and then a feature `seen`, both reacting to `rejected`, on a scratch root whose active `001-a` holds `change.jsonl` with two `rejected` lines and whose active `002-b` holds one, where `mover` renames the folder `001-a` to `openspec/changes/archive/001-a` when it is called for `001-a`, returns the row's result, and does nothing for `002-b`
- **THEN** `mover` is called once for `001-a`, `seen` is never called for `001-a`, both are called once for `002-b`, `openspec/changes/001-a` does not exist, `openspec/changes/archive/001-a` holds no `.run/delivered` folder, and the failures are the row's, with no warning:

| `mover` returns | Failures |
|---|---|
| `Ok` | none |
| `Err` of `FeatureError::failed("mover", "no")` | one, for the feature `mover`, the event `rejected` and the change `001-a`, with the error's display |
