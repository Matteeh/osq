---
title: The Rust agents kernel reads a gate agent's findings and decides by rule
depends_on: []
verify: sh scripts/verify-rust.sh
features:
  reads: [rust-loop, watcher-and-harness]
---
## Goal

Configurable agents plug in at hook points (ADR 031 section 6). A gate
agent only reports; osq decides (section 7). The agents kernel, empty
today, gains the three pure pieces the first agent gate, the validator at
`before_land`, will be built on: it parses a findings file, reads the
override record, and turns findings, overrides and the agent's exit into a
pass or a block by one rule.

## Verify

`sh scripts/verify-rust.sh` runs the format check, clippy with pedantic
lints, every Rust test and the mutation check on the lines this change
touches. Its tests cover each severity, an unanchored error, an override, a
crash, a timeout and invalid output.

## Non-goals

- Spawning agents, the tree guard, hook points in the loop, and the `osq override` command.
- The validator's prompt, and moving the TypeScript validator's `findings.json` onto this format.
- Counting overrides per agent in reports; the verdict lists them so a later item can count them.
- Reading the blocking severity from `osq.toml`; the caller passes it.

## Surface

- Added: the gate findings file format, a JSON object with a `findings` array of `severity`, `anchor`, `problem` and `suggestion`.
- Added: the override record `.run/agents/<agent>/overrides.jsonl`, one `{"finding", "reason"}` object per line, read only.

## Decisions

- ADR 006: the agent's judgement becomes firm only through `gate_verdict`; a crash, a timeout or unreadable output blocks.
- ADR 022: the kernel depends on core only, plus `serde_json` and `sha2` from the workspace; no feature calls it yet.
- ADR 023: parsing, ids, overrides and the verdict are small pure functions; only `read_overrides` touches a file.
- ADR 024: each public function carries `Implements:` tags, and each test names its scenario.
- ADR 025: the override record is append-only JSON lines, as osq's other records are.
- ADR 026: no OpenSpec changes.
- ADR 027: no scheduling changes.
- ADR 028: no feature changes.
- ADR 029: no config changes; the caller passes the blocking severity.
- ADR 030: no feature events; a later item turns a block into an event.
- ADR 031: this is section 7's rule, steps 1 to 4 and 6; the tree guard and the counts are later items.
- ADR 032: every function is synchronous.

## Assumptions

- Check the two new formats before approving, since agents and `osq override` will write them: findings as `{"findings": [{"severity": "error"|"warning", "anchor"?: {"file", "line"} | {"capability", "requirement"}, "problem", "suggestion"}]}`, and overrides as `.run/agents/<agent>/overrides.jsonl` lines of `{"finding": "<id>", "reason": "<text>"}`.
- A finding's id is the first 12 hex digits of SHA-256 over severity, anchor and problem, so a human can name it in `osq override` and it survives a rerun that finds the same thing; a changed suggestion keeps the id.
- Two severities are enough for now; the blocking threshold is `error` by default, as ADR 031 says.

## Contract

The delta below holds the contract: rust-agents "Findings file", "Finding
overrides" and "Gate verdict".

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-agents/spec.md`: ADDED "Findings file", "Finding overrides" and "Gate verdict".
