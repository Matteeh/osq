---
title: A land stopped by a red verify after a sync names osq retry as well as osq plan
depends_on: []
verify: node -e "const c=require('child_process');for(const a of [['pnpm',['verify']],['sh',['scripts/verify-rust.sh']]]){const r=c.spawnSync(a[0],a[1],{stdio:'inherit'});if(r.status!==0)process.exit(1)}"
features:
  reads: [cli-foundation, watcher-and-harness, web-inspection, metrics-and-reporting, spec-lint-and-approve]
---
## Goal

When `osq land <id>` stops because the verify on the merged tree went red
(`sync_verify_red`), every surface tells the human to run `osq plan <id>`.
On 2026-10-27, 357's land went red only because stray processes failed a
doctor test, and the fix was `osq retry 357 change` once they were gone;
replanning would have changed nothing. The stop now names both ways out,
so the human picks the right one from the evidence: the land refusal, the
next step in `osq show` and `osq status`, and the inbox row, in TypeScript
and Rust.

`osq plan <id>` stays the command everywhere, so the JSON `command`, the
dashboard and the planner start button keep working; the retry advice is
added to the text around it.

## Verify

The verify runs `pnpm verify` (the TypeScript typecheck, build, tests and
lint) and then `sh scripts/verify-rust.sh` (format, clippy, every Rust test
and the mutation check), and fails when either fails. It proves both
implementations print the new texts.

## Non-goals

- Deciding by itself whether a red verify came from the change.
- Retrying automatically.
- The `osq inbox` dispatcher's cards, the steering prompt, and the sync stop
  message printed when the land first goes red.
- Rust land, which does not refuse a steered change yet.
- Conflict and requirement-changed stops, which keep `osq plan <id>` alone.

## Surface

- Changed: the land refusal of a change whose first steering trigger is the
  change's `sync_verify_red` regression ends `run osq retry <id> change when
  the red verify came from outside the change, or osq plan <id> when the
  change itself must change`.
- Changed: that change's next-step detail, in `osq show`, `osq status` and
  `osq --json`, is `needs steering, or osq retry <id> change if the red
  verify came from outside the change`.
- Changed: that change's inbox row ends `— osq plan <id>, or osq retry <id>
  change if the red verify came from outside the change`.

## Decisions

- ADR 003: only texts change; land writes nothing new.
- ADR 006: osq names both commands and the human chooses; osq does not guess the cause.
- ADR 008: the read index is untouched.
- ADR 012: the watch service is untouched.
- ADR 013: the dashboard shows the new detail as text; no new write.
- ADR 016: the TypeScript texts stay in the status-inspection and version-control slices.
- ADR 018 and ADR 019: the planner start button still shows, because eligibility checks that the detail starts with `needs steering`.
- ADR 021: autopilot reads the same next step; the command is unchanged.
- ADR 022: Rust show and inbox each derive the text from their own markers; neither calls the other.
- ADR 023: the condition is one small named function in each place.
- ADR 024: each changed scenario is named by its test, and new code carries `Implements:` tags.
- ADR 025: no file format changes; JSON keeps its fields.
- ADR 026: no OpenSpec changes.
- ADR 027: no scheduling changes.
- ADR 028: commands and errors keep their shape.
- ADR 029: no config changes.
- ADR 030: no feature events change.
- ADR 031: no loop changes.
- ADR 032: no runtime changes.

## Assumptions

- The advice applies to an active change as well as an archived one whenever the first steering trigger is the change-level `sync_verify_red` regression, because `osq retry <id> change` clears it in both, and the inbox text sees only the item (`inbox.ts` is at its line budget, so it cannot carry an archived flag).
- "First trigger" is the one every surface already shows; a change with a task trigger first keeps its old texts.
- An inbox row with an automatic planner record keeps its old text.

## Contract

The deltas below hold the contract: the next-step detail, the inbox row and
planner eligibility in status-inspection, the land refusal in
version-control, and the Rust show and inbox lines in rust-show and
rust-inbox.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/status-inspection/spec.md`: MODIFIED "Next step detail and format", "Steering inbox items" and "Planner start eligibility".
- `specs/version-control/spec.md`: MODIFIED "Land refusals".
- `specs/rust-show/spec.md`: MODIFIED "Show status and next step".
- `specs/rust-inbox/spec.md`: MODIFIED "Needs-you items" and "Archived items".

No two tasks share a file.
