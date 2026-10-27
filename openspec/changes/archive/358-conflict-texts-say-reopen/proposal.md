---
title: Conflict texts say approval reopens the owning tasks, not that it restarts the change
depends_on: []
verify: node -e "const c=require('child_process');for(const a of [['pnpm',['verify']],['sh',['scripts/verify-rust.sh']]]){const r=c.spawnSync(a[0],a[1],{stdio:'inherit'});if(r.status!==0)process.exit(1)}"
features:
  reads: [spec-lint-and-approve, rust-approve, status-inspection, watcher-and-harness]
---
## Goal

Since 347 (Rust) and 353 (TypeScript), approving past a conflict merges the
default branch into the change's branch and reopens only the tasks that own
a conflicted file, plus every task after the first of them; a conflicted
file in the change folder, or one no task owns, stops the change for
planning. The sync's conflict stop and the steering prompt still say that
approval restarts the branch and every task runs again. Both TypeScript and
Rust should say what happens, with the same words.

## Verify

The verify runs `pnpm verify` (the TypeScript typecheck, build, tests and
lint) and then `sh scripts/verify-rust.sh` (format, clippy, every Rust test
and the mutation check), and fails when either fails. It proves both
implementations print the new texts.

## Non-goals

- Changing what approval does on a conflict.
- Land's other refusals, the sync's other stops, and the steering lines for
  other triggers.

## Surface

- Changed: the `sync_conflict` stop message of `osq sync`, `osq land` and the
  watcher's sync ends `run osq plan <id>, and approving the revised plan reopens the tasks that own those files and every task after them`.
- Changed: the `osq plan <id>` steering prompt for a `conflict` trigger
  replaces its two restart lines with `Approval merges <default branch> into osq/<folder>, keeps each done task whose files did not conflict, and reopens the tasks that own a conflicted file and every task after them.`
  and `Approval stops the change for planning when a conflicted file lies in the change folder or no task's scope holds it, so give each conflicted file an owning task. Revise any task the conflict shows is wrong.`

## Decisions

ADR 001: config loading is untouched.
ADR 003: only texts change; osq's git writes are as before.
ADR 004 and ADR 005: no OpenSpec validator changes.
ADR 006: approval stays a human tap; the prompt only tells the planner what approval will do.
ADR 010: the validator is untouched.
ADR 012: the watch service is untouched.
ADR 015: the MCP tools are untouched.
ADR 018 and ADR 019: the steering planner, started by autoSteer or a tap, gets the new lines in the same prompt; nothing else about it changes.
ADR 021: autopilot is untouched.
ADR 022: the text stays in the sync kernel and the plan feature that own it; no feature calls another.
ADR 023: no new functions; existing docs stay.
ADR 024: existing `Implements:` and `Covers:` tags stay; the changed tests keep their scenarios.
ADR 025: no file format changes; the goldens are TypeScript's output, printed again.
ADR 026: no OpenSpec changes.
ADR 027: no scheduling changes.
ADR 028: commands and errors keep their shape.
ADR 029: no config changes.
ADR 030: no feature events change.

## Assumptions

- The reopen and the planning stop are described as rust-approve's conflict reopen does them: a path in the change folder, or one no task's scope holds, stops for planning; otherwise the owners and every task after the first owner reopen. TypeScript's 353 matches it.
- Tasks 2 and 3 print their goldens again from the worktree's `dist` after task 1, which `pnpm build` rebuilds there. If a print would change more than the conflict lines, the executor edits only those lines by hand.

## Contract

The deltas below hold the contract: the conflict stop in version-control,
rust-sync and rust-land, and the steering lines in cli-foundation and
rust-plan.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/version-control/spec.md`: MODIFIED "Default branch sync".
- `specs/cli-foundation/spec.md`: MODIFIED "Planning a change that needs steering".
- `specs/rust-sync/spec.md`: MODIFIED "Default-branch resolution" and "Sync change".
- `specs/rust-land/spec.md`: MODIFIED "Active sync", "Land sync" and "Sync command".
- `specs/rust-plan/spec.md`: MODIFIED "Steering prompt".

No two tasks share a file.
