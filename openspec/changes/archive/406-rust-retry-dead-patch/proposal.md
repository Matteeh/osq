---
title: Opt-in retry from the dead patch after a gate-only death
depends_on: ["405"]
verify: sh scripts/verify-rust.sh
features:
  reads: [rust-core, rust-storage, rust-retry, watcher-and-harness]
---
## Goal

When a task finishes its work but dies only on a gate, the retry starts
from scratch. 301 task 3 died on the test gate after 25 minutes of work,
and its retry could time out redoing it. The work is not lost: a dead task
in a worktree saves it as `.run/dead/<task>.patch`, and a retry keeps that
file.

Since 300, the gates this change covers killed 7 of 80 dead attempts:

| Dead reason | Attempts |
|---|---|
| `scope_violation` | 5 |
| `undeclared_test_change` | 2 |

`own_folder_path` killed 6 more after a green verify. It is left out
because its fix is an edit inside files the task may keep, not leaving
paths out.

With the new opt-in `[retry]` `fromDeadPatch` in `osq.toml`, a retry of
such a task applies its dead patch before pi starts, leaves out the paths
that would break the gate again, and tells pi in its prompt what it
restored and what it left out. Every gate then checks the restored files
as the executor's own. Without the setting, nothing changes.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with
the corpus tests, and the mutation check on the changed lines. The new
tests prove each scenario: the vcs tests apply patches in scratch git
repositories, the config and init tests read texts and the template, the
prompt test builds prompts from the prompt fixture, and the run test runs
a task twice in a scratch worktree with a fake pi, once to die on a gate
and once as its retry.

## Non-goals

- Starting from the patch after a red verify, a timeout or a crash.
- The `own_folder_path` gate.
- Restoring in the checkout, where a dead task saves no patch.
- A new event for the restore. The prompt and the task's commit show it.
- Changing TypeScript's retry, or turning the setting on for osq itself.

## Surface

- Added: `[retry]` table in `osq.toml`, with `fromDeadPatch` (default `false`) (config key).
- Added: the executor prompt section `Restored Work:`, given only when a retry restored a dead patch.

## Decisions

- ADR 022: no feature calls another. The run feature reads the patch the retry feature kept, and git work goes through the vcs kernel's new `apply`.
- ADR 023: the restore is its own module, `feature/restore.rs`, called from the start request.
- ADR 024: every public function names its `Implements:` and every test its `Covers:`.
- ADR 025: no stored format changes. The patch is read as "Dead task commit" writes it, and no event is added.
- ADR 026: no OpenSpec CLI runs.
- ADR 027: unchanged. A retried task is scheduled as before.
- ADR 028: no command or feature is added.
- ADR 029: `[retry]` is read in the config kernel, strict about unknown keys, with no TypeScript counterpart.
- ADR 030: no reaction is added.
- ADR 031: unchanged. The restore runs inside a task the scheduler started.
- ADR 032: `apply` is one bounded git command, as every vcs command is.
- ADR 033: unchanged. Autopilot's retried tasks restore as any task does.

## Assumptions

- The paths that broke the gate are the ones the gate would refuse now. The run checks the restored tree with the same `audit_scope` the gate uses, which also catches a frozen test change that a scope death's marker never listed.
- A patch that no longer applies, such as after a sync merged `main` into the branch, falls back to a start from scratch without telling pi.
- The new setting lives in its own `[retry]` table rather than `[gates]`, because the pinned test of the template's `[gates]` lines would otherwise change.
- 406 depends on 405 because both modify rust-config "Config file" and rust-init "Init config file", and the deltas here hold 405's text.

## Contract

The deltas below hold the contract:

- rust-vcs: `apply`.
- rust-config: the `[retry]` table and the `retry` key.
- rust-init: the template lists the retry setting.
- rust-run: the restored-work prompt and the restore step.

## Human steps

### Before approval

None

### After landing

- To try it on a project, add `[retry]` with `fromDeadPatch = true` to its `osq.toml`.

## Delta

- `specs/rust-vcs/spec.md`: ADDED "Patch apply".
- `specs/rust-config/spec.md`: ADDED "Retry settings"; MODIFIED "Config file" (the `retry` key, on 405's text), its scenarios kept.
- `specs/rust-init/spec.md`: MODIFIED "Init config file", on 405's text, its scenarios kept and "Config template lists the retry setting" added.
- `specs/rust-run/spec.md`: ADDED "Prompt restored work" and "Restore from the dead patch".

No file is shared between tasks.
