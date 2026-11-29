---
title: "osq queue approve records the queue approval in Rust"
depends_on: []
verify: sh scripts/verify-rust.sh
features:
  reads: [cli-foundation, status-inspection, spec-lint-and-approve, rust-vcs, rust-config]
---
## Goal

ADR 033's human gate is one `osq queue approve` over the whole queue. Rust
`osq queue` only prints the queue. This change ports the approval:

- Storage reads and writes `openspec/.run/queue-approval.md` with
  TypeScript's bytes, and tells whether an item is approved, unapproved or
  changed since approval.
- `osq queue approve` records who approved, when, and each item's hash, and
  clears an autopilot stop.
- `osq queue` shows the approval line and each item's approval, as
  TypeScript does.
- Once the queue has an approval, the inbox lists each item that the next
  `osq queue approve` would cover (ADR 033 decision 3).

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with
the corpus tests, and the mutation check on the changed lines. The new
tests prove the record against TypeScript-printed fixtures, run
`queue approve` and `queue` through `PlanFeature`, and run the inbox
through `InboxFeature`. Task 4's own verify runs `tests/rust-adrs.test.ts`.

## Non-goals

- Autopilot acting on the record. That is the queue item `rust-autopilot`.
- The `Autopilot is off` line TypeScript prints. Rust has no
  `[autopilot]` table yet, and the config kernel refuses unknown keys, so
  `rust-autopilot` adds the line together with the table.
- The `OSQ_SERVER` refusal. Rust has no remote CLI.
- Writing `autopilot-stop.md`. Only its removal is in scope.

## Surface

- Added: `osq queue approve` in Rust (command), with the output `Approved <n> queue items (<hash>)`.
- Changed: Rust `osq queue` prints `Approved by <approver> at <approved_at> (<hash>)` and ends each item's line with ` approved`, ` changed since approval` or ` not approved` once a queue approval exists.
- Changed: the `queue` command's usage is `[approve]`.
- Added: inbox needs-you kind `queue-item`, with the JSON key `queueItem` (`slug`, `approval`).

## Decisions

- ADR 022: the plan feature writes the record through the storage kernel, and the inbox reads it there. No feature calls another.
- ADR 023: each step is a small named function. `queue/approve.rs` orchestrates the IO.
- ADR 024: every public function names its `Implements:` and every test its `Covers:`.
- ADR 025: `queue-approval.md` keeps TypeScript's bytes, proven against TypeScript-printed fixtures, so either osq reads the other's record.
- ADR 026: no OpenSpec CLI runs.
- ADR 027: unchanged.
- ADR 028: `approve` is an argument of the existing `queue` command, not a new command.
- ADR 029: the approver comes from git only when `vcs.enabled` is set in `osq.toml`, as TypeScript does.
- ADR 030: unchanged. No event is added; the record is a file.
- ADR 031: unchanged. The loop reads no hold from the record yet.
- ADR 032: synchronous, with no new thread.
- ADR 033: this is the item its Enforcement names `rust-queue-approve`, decision 3. Its `checks` gain the three new tests, and the not-enforced bullet goes.

## Assumptions

- The inbox lists queue items only once a queue approval record exists. Without one, every item would be unapproved, and a project that does not use autopilot would see its whole queue in Needs you. `rust-autopilot` can show them without a record when autopilot is on.
- The inbox lists every item the approval does not cover, including items that already have a change. Those come up only when someone edited the queue text after approving it.
- `--approve`, `Approve` and `approve x` are refused with the existing `expected no arguments` usage error, so the pinned queue argument tests keep their texts.
- This change runs after 399 (rust-plan-run). Both write the plan and storage crates, so the watcher runs them one after another. No file needs a merge, because the new code goes in new files or in functions 399 does not touch. `feature.rs` is the exception: its queue branch is shared, but 399 changes only the `plan` branch.

## Contract

The deltas below hold the contract:

- rust-storage: the queue approval record and the item hashes.
- rust-plan: `queue approve`, the queue view with the approval, and the arguments.
- rust-inbox: the queue items and their JSON.
- rust-core: ADR 033's checks.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-storage/spec.md`: ADDED "Queue approval record" and "Queue item hashes".
- `specs/rust-plan/spec.md`: MODIFIED "Plan feature" (the queue usage) and "Queue arguments" (its scenario is kept, and "Queue approve argument errors" is added); ADDED "Queue approve" and "Queue approval text".
- `specs/rust-inbox/spec.md`: MODIFIED "Inbox JSON" (the `queue-item` kind) and "Needs-you order" (queue items last); ADDED "Queue approval items". The existing scenarios are kept.
- `specs/rust-core/spec.md`: MODIFIED "Rust rebuild decisions", with ADR 033's new checks.

No file is shared between tasks.
