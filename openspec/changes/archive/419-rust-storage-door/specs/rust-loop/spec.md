## MODIFIED Requirements

### Requirement: Delivery cursor
A feature's cursor for a change SHALL be read and written through
rust-storage "Delivery cursors", which keeps it in the file
`.run/delivered/<feature name>` in the change folder: one JSON object
mapping each event file's name to its byte offset. A missing cursor file is
an empty object. A cursor file that is not such an object SHALL give a failure
`cursor <path relative to the change folder> is not valid` and deliver
nothing to that feature for that change.

#### Scenario: Cursor files
- **WHEN** delivery of the feature `seen` to `001-a` finds the row's cursor file
- **THEN** the row's outcome holds:

| Cursor file | Outcome |
|---|---|
| none, after delivering 12 bytes of `change.jsonl` | `.run/delivered/seen` holds `{"change.jsonl":12}\n` |
| `{"change.jsonl":12,"1.jsonl":0}\n` | it is read, and rewritten with sorted keys when an offset moves |
| `[1]\n` | one failure `cursor .run/delivered/seen is not valid`, and `seen` is not called |
