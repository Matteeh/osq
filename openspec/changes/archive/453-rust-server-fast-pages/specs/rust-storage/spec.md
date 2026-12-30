# Spec Delta: rust-storage

## ADDED Requirements

### Requirement: Remembered records
The readers below SHALL keep what they build from each file in a `FileMemo` of
rust-specs "Remembered files", so a process that answers again reads only the
metadata of a file that did not change. Their results SHALL stay as their own
requirements say, and a change of a file SHALL show in the next call.

| Reader | Files |
|---|---|
| `read_task_history`, `read_task_sizes` | `.run/events/<task>.jsonl` |
| `read_stream_activity`, `read_dependencies_added` | each stream they read |
| `read_latest_validation`, and the archive time of `read_change_times` | `.run/events/change.jsonl` |
| `read_task_sizes`, the title and acceptance items | `tasks/<task>.md` |
| `read_change_fixes` | `proposal.md`, or `spec.md` |
| `read_result_disclosures` | `.run/results/<n>.md` |
| `read_now_facts`, whether a task is manual | `.run/done/<task>` |

Parsing an event line SHALL take its `data` out of the parsed line, not copy it.

#### Scenario: A change seen by every reader
- **WHEN** a test writes a change folder, waits until it is kept, calls every reader of the table twice, then writes other values of the same length into every file and calls them again
- **THEN** both first calls give the first values, and the call after the change gives the new ones
