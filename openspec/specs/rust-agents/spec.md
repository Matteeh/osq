# rust-agents Specification

## Purpose
The agents kernel reads the agent folders, each with a skill file, a config and an output contract, which each harness turns into its tool's native form.

## Requirements

### Requirement: Code ownership
<!-- source: crates/kernel/agents/** -->
The rust-agents capability SHALL own the `osq-kernel-agents` crate: its
manifest, its source, its tests and their fixtures.

#### Scenario: Agents crate ownership
- **WHEN** file ownership is resolved for the agents kernel
- **THEN** system maps `crates/kernel/agents/**` to rust-agents

### Requirement: Findings file
`parse_findings(text) -> Result<Vec<Finding>, FindingsError>` SHALL read a
gate agent's findings file: one JSON object whose `findings` key is an
array, `{"findings": []}` being a run with no findings. Each entry SHALL be
an object with `severity`, `error` or `warning`; `problem` and `suggestion`,
non-empty strings, trimmed; and an optional `anchor`, either `{"file":
<non-empty path>, "line": <positive integer>}` or `{"capability":
<non-empty>, "requirement": <non-empty>}`. Any other text SHALL fail with a
`FindingsError` whose display names the first problem: `not JSON`, `no
findings array`, or `finding <n>: <field> is missing or invalid`, with `<n>`
counted from 1. Findings keep their file order.

Each finding SHALL carry an `id`: the first 12 hex digits of the SHA-256 of
its severity, its anchor written as `<file>:<line>`, `<capability>:
<requirement>` or empty, and its problem, joined by newlines, so the same
finding keeps its id across runs and file orders.

#### Scenario: Findings parsed
- **WHEN** `parse_findings` reads each row's text
- **THEN** it gives the row's result:

| Text | Result |
|---|---|
| `{"findings": []}` | no findings |
| `{"findings": [{"severity": "error", "anchor": {"file": "src/a.rs", "line": 3}, "problem": " no test ", "suggestion": "add one"}]}` | one `Error` finding anchored at `src/a.rs` line 3, problem `no test`, suggestion `add one` |
| `{"findings": [{"severity": "warning", "anchor": {"capability": "orders", "requirement": "Totals"}, "problem": "vague", "suggestion": "name the rounding"}]}` | one `Warning` finding anchored at `orders` / `Totals` |
| `{"findings": [{"severity": "error", "problem": "slow", "suggestion": "cache it"}]}` | one `Error` finding with no anchor |
| `not json` | the error `not JSON` |
| `{"results": []}` | the error `no findings array` |
| `{"findings": [{"severity": "fatal", "problem": "x", "suggestion": "y"}]}` | the error `finding 1: severity is missing or invalid` |
| `{"findings": [{"severity": "error", "anchor": {"file": "a.rs", "line": 0}, "problem": "x", "suggestion": "y"}]}` | the error `finding 1: anchor is missing or invalid` |
| `{"findings": [{"severity": "error", "problem": "", "suggestion": "y"}]}` | the error `finding 1: problem is missing or invalid` |

#### Scenario: Finding ids are stable
- **WHEN** `parse_findings` reads the same two findings in either order, and once with a different suggestion
- **THEN** each finding has the same `id` every time, the two ids differ, and each id is 12 lowercase hex digits

### Requirement: Finding overrides
`read_overrides(path) -> Vec<Override>` SHALL read a change's override
record for one agent, `.run/agents/<agent>/overrides.jsonl` in the change
folder, one JSON object per line with non-empty strings `finding`, the
finding's `id`, and `reason`, and SHALL give them in file order. A missing
file SHALL give none. A line that is not such an object SHALL be passed
over. The kernel SHALL never write the record; `osq override` will.

#### Scenario: Overrides read
- **WHEN** `read_overrides` reads a record holding a valid line for finding `aaaaaaaaaaaa` with reason `known flake`, the line `not json`, a line with an empty `reason`, and a valid line for `bbbbbbbbbbbb`, and then a path that does not exist
- **THEN** it gives the overrides for `aaaaaaaaaaaa` and `bbbbbbbbbbbb` in that order, and none for the missing path

### Requirement: Gate verdict
`gate_verdict(exit, findings, overrides, blocking) -> Verdict` SHALL decide
a gate by rule, as ADR 031 section 7 says. `exit` is `Finished`, `Crashed`
with the exit code, or `TimedOut`; `findings` is what `parse_findings`
gave; `blocking` is the lowest severity that blocks, `Error` or `Warning`.

1. `Crashed` SHALL block with the reason `agent exited <code>`, and
   `TimedOut` with `agent timed out`, whatever the findings.
2. Unreadable findings SHALL block with `findings unreadable: <the
   FindingsError's display>`.
3. A finding without an anchor SHALL count as a `Warning`.
4. A finding whose `id` an override names SHALL not block, and the verdict
   SHALL list it as overridden.
5. Every other finding at `blocking` or above SHALL block, listed in file
   order; with none, the gate SHALL pass, listing the rest as warnings.

#### Scenario: Verdicts by rule
- **WHEN** `gate_verdict` runs with the row's exit, findings, overrides and blocking severity
- **THEN** it gives the row's verdict:

| Exit | Findings | Overrides | Blocking | Verdict |
|---|---|---|---|---|
| `Finished` | none | none | `Error` | pass, no warnings |
| `Finished` | one anchored `Error` | none | `Error` | block on that finding |
| `Finished` | one anchored `Warning` | none | `Error` | pass, that finding as a warning |
| `Finished` | one anchored `Warning` | none | `Warning` | block on that finding |
| `Finished` | one unanchored `Error` | none | `Error` | pass, that finding as a warning |
| `Finished` | one anchored `Error` | its id | `Error` | pass, that finding overridden |
| `Finished` | two anchored `Error`s, the first overridden | the first's id | `Error` | block on the second only |
| `Finished` | unreadable, `not JSON` | none | `Error` | block, `findings unreadable: not JSON` |
| `Crashed` with 2 | none | none | `Error` | block, `agent exited 2` |
| `TimedOut` | one anchored `Warning` | none | `Error` | block, `agent timed out` |
