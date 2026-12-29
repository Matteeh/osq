---
title: Rust features reach osq's state only through storage
depends_on: ["409"]
verify: sh scripts/verify-rust.sh
check: pnpm verify
features:
  reads: [rust-vcs, rust-specs, cli-foundation, spec-lint-and-approve]
---
## Goal

osq's state is moving from files to a database (ADR 035). That is a change to
one crate only if no other crate knows which files hold the state. Today 113
source files outside the storage kernel name them.

This change stops that number from growing and opens the way for it to fall:

1. The storage kernel gets one door, `ChangeState`: append an event, write a
   marker with its event, keep a reader's place, hold a change's lock.
2. The loop's cursors and lock go through that door.
3. The lint feature goes through it completely and names no state file any more.
4. A gate fails the verify when any crate names state in more files than today.

Every byte osq writes stays the same.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines. `pnpm verify` runs
once as the change's `check`, because the last task edits a TypeScript test.

Tasks 1 to 4 were built in a throwaway clone on 2026-12-28. The whole script
passed there: every test, the corpus tests and the mutation check, with 69
mutants tested and none missed.

## Non-goals

- Moving the other features. Each is a later change that lowers its number.
- Any database, or any change to a stored format.
- Moving delivery's reading of event files, which still knows their names.
- Giving a fact an event it lacks today. The list below is for the changes that do.

## Surface

None

## Decisions

- ADR 022: features still share only events and storage; the door is in the storage kernel, below them.
- ADR 023: one small file per part of the door, each with small named functions.
- ADR 024: each public item names its `Implements:`, and each new test its `Covers:`.
- ADR 025: no stored format changes, and every file keeps its bytes.
- ADR 026: no OpenSpec work.
- ADR 027: unchanged. Nothing is scheduled differently.
- ADR 028: no command or feature is added.
- ADR 029: no config key is added; the accepted numbers are a rule in the linter and not a setting.
- ADR 030: delivery stays at least once, and its cursor keeps its file and format. It is now an opaque value to the loop.
- ADR 031: the loop still decides who waits for a change's lock and who is refused. Storage only holds the file.
- ADR 032: everything stays synchronous.
- ADR 033: unchanged.
- ADR 034: this is the first step of section 4, and its gate joins the ADR's `checks`.
- ADR 035: this is step 1 of section 6; the same gate joins its `checks`.

## Assumptions

- `ChangeState` is made from a project and a change's folder name, or from a folder a listing or a reaction already gave. The second way stays until the reactions themselves name a change instead of a folder.
- The gate fails when a crate's number grows. It does not fail when files go away and the list still holds the old number, so a change that removes one is not stopped for a list outside its scope. The change that moves a feature lowers the number.
- Splitting a file that names state into two that both do counts as growth. The way out is to go through storage.
- `lint` now asks the vcs kernel whether another change is approved, instead of its own copy of that code. The answer is the same, except when git itself fails on the first question: that change then counts as not approved.

## Contract

The deltas below hold the contract.

### Facts that only a marker holds today

ADR 034 says that a fact no event tells would be lost in the move, so each needs
an event first. Compared on 2026-12-28, the marker files against the event types
of rust-core:

| Marker | What no event says |
|---|---|
| `approved` | the first approval and its hash; only a steered approval writes an `approved` event |
| `approver` | who approved |
| `base`, `requirements-base` | the commits the change and its requirements start from |
| `stacked-on` | which changes it waits for or is built on, and why |
| `done/<task>` | the scope hash, each file's hash and the resolver version |
| `dead/<task>.md` | the command, exit code, fingerprint and output; the `dead` event has only the reason |
| `dead/<task>.patch` | the work of the failed attempt |
| `results/<task>.md` | what the executor wrote |
| `running/<task>.pid` | that a task runs now, for as long as no end is recorded |
| `delivery.lock`, `delivered/` | who holds the change and how far each feature has read; bookkeeping, no event needed |
| `archive-specs.json`, `archive-tried` | an archive's progress; bookkeeping, no event needed |
| `manifest.json` | the notices and hashes of the plan |
| `openspec/.run/queue-approval.md`, `autopilot.md`, `autopilot-stop.md` | the queue's approval, its running work and why it stopped; the queue has no events at all |

`rejected.md`, `paused.md` and the regression notes have events (`rejected`,
`paused`, `regressed`), and `plan-run.md` has `plan_ran` and `plan_linted`, except
for the seal it records. `plan.jsonl` is a log of its own.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-storage/spec.md`: ADDED "Change state", "Event append", "Marker with event", "Delivery cursors" and "Change lock file".
- `specs/rust-loop/spec.md`: MODIFIED "Delivery cursor" (kept through storage).
- `specs/rust-lint/spec.md`: MODIFIED "Plan run lint reaction" (one storage call).
- `specs/rust-linter/spec.md`: ADDED "State names", "Workspace state names", "State name growth" and "State stays behind storage".
- `specs/rust-core/spec.md`: MODIFIED "Rust rebuild decisions" (the gate's test in the checks of ADRs 034 and 035).

No two tasks share a file. Tasks 2 and 3 need task 1, task 4 counts after them,
and task 5 names task 4's test.
