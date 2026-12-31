# Spec Delta: rust-approve

## MODIFIED Requirements

### Requirement: Rejection record
`reject` SHALL create `openspec/changes/rejected/`, rename the folder into
it, write `.run/rejected.md` as `---\nreason: <r>\ntimestamp: <t>\n---\n`,
and append `{"data":{"reason":<r>},"timestamp":<t>,"type":"rejected"}` and
`\n` to `.run/events/change.jsonl`, with the keys in the order every other
event has. `<r>` is the trimmed reason and `<t>`
the UTC time as `YYYY-MM-DDTHH:MM:SS.mmmZ`, each as a JSON string. It prints
`Rejected <id> (<folder>)`, `  Reason: <reason>` and `  Destination: <path>`.

#### Scenario: Rejection files
- **WHEN** `reject` runs with the arguments `--reason`, `  why "x"  `, `1` on the "Reject outcomes" root with no other files, and the test reads the clock before and after
- **THEN** `openspec/changes/001-a` is gone, `openspec/changes/rejected/001-a` holds `proposal.md` and both task files with their bytes, its `.run/rejected.md` is `---\nreason: "why \"x\""\ntimestamp: "<t>"\n---\n`, its `.run/events/change.jsonl` is the one line `{"data":{"reason":"why \"x\""},"timestamp":"<t>","type":"rejected"}` and `\n`, and the output is `Rejected 001 (001-a)\n  Reason: why "x"\n  Destination: <root>/openspec/changes/rejected/001-a\n`, where `<t>` is one UTC time between the two clock readings, written to the millisecond
