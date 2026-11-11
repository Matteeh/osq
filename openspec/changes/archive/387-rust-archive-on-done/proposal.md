---
title: The Rust archive feature archives a change when its last task is done
depends_on: ["384"]
verify: sh scripts/verify-rust.sh
check: node --import tsx --import ./tests/git-test-env.ts --test tests/rust-adrs.test.ts
features:
  reads: [rust-storage, rust-retry, rust-run, rust-watch, cli-foundation, spec-lint-and-approve]
---
## Goal

In the Rust loop nothing archives a finished change: a lane runs tasks and
stops, and a human runs `osq archive`. ADR 031 makes archiving the archive
feature's reaction to the last task's `done`. With this change the archive
feature reacts to `done`, `done_manual` and `retry`: when every task of the
change is done it archives the change as `osq archive <id>` does, gates
included. A failed archive is reported once for the event that caused it.
The loop kernel learns that a reaction may move its change folder away, so
delivery leaves no folder behind where the change was.

## Verify

`sh scripts/verify-rust.sh`

It runs the Rust format check, clippy, every workspace test and the mutation
check on the lines the change touches. The archive feature's new
`archive_reaction.rs` proves the reaction by calling `react`, and
`archive_delivery.rs` proves it through `run_command` and through a loop
pass. The loop kernel's new `delivery_moved.rs` proves delivery ends when a
reaction moves the folder. The `check` runs the ADR test, which proves ADR
031's new check files exist.

## Non-goals

- Landing after the archive; the loop's land schedule (386) does that.
- The validator.
- Finishing an archive a crash interrupted, as TypeScript's `archive-catch-up.ts` does. Such a change keeps `.run/archive-specs.json`, the next try is refused for it, and that refusal is reported once.
- Writing an `archived` event in Rust.
- Any change to what `osq archive <id>` does or prints.

## Surface

- Changed: under the Rust loop, and after any Rust command that delivers events, a change whose tasks are all done is archived by itself.
- Added: `.run/archive-tried` (file in a change folder), holding the event line whose archive failed.
- Changed: a failed automatic archive shows in the `osq watch` log, and on stderr of the command that delivered it, as `archive could not handle <event> for <folder>: archive failed: <message>`.

## Decisions

- ADR 003: the reaction runs the archive command's own code, which alone commits in the change's worktree; no agent runs git.
- ADR 006: whether to archive is a deterministic rule over the change's files; no model is asked.
- ADR 022: the archive feature calls no other feature; it reads `done`, `done_manual` and `retry` events the run and retry features append.
- ADR 023: the reaction is small named functions in its own module under the archive crate.
- ADR 024: new code is tagged `Implements: rust-archive/done-reaction` or `rust-loop/event-delivery`, and each test names its `Covers:` scenario.
- ADR 025: `.run/archive-tried` is a new file only Rust writes; every other file keeps its format.
- ADR 026: no spec parsing changes.
- ADR 027: no scheduling changes.
- ADR 028: `ArchiveFeature` keeps its one command; only `reacts_to` and `react` are added.
- ADR 029: no config key is added.
- ADR 030: the reaction is safe to rerun: an archived change is no longer delivered to, a change with an open task is passed over, and a failed event is remembered. Delivery gains one rule: it ends for a change whose folder a reaction moved.
- ADR 031: archiving is the archive feature's reaction, and the loop gains no step. The ADR's checks name the two new archive tests.
- ADR 032: the reaction is synchronous and runs on the thread that delivers.

## Assumptions

- The reaction also reacts to `retry`, which the brief does not name. Without it, a change whose archive verify went red stays unarchived after a human fixes it and runs `osq retry <id> change`, because no new `done` event follows. With it, that retry archives the change.
- A failure is remembered per event, in `.run/archive-tried`, not per change. A later `done`, `done_manual` or `retry` event tries the archive again, and a failure then is reported again. This covers failures that leave no record of their own, such as a delta that does not merge.
- A change with every done marker but a state that is not done, such as a regressed task, is tried and refused with `<folder> is not done`, once per event. That is noise in a rare case, and it tells the human why the change did not archive.
- Any Rust command that delivers events can now archive a finished change, not only the loop: delivery runs after every command (ADR 030). A human who runs `osq-rs retry <id> change` on a regressed, finished change sees it archived by that command.
- The existing CLI tests were run against a stub of the reaction and none changed, so no existing test is in scope beyond the ADR test.
- 388 and later changes that edit ADR 031's checks must be approved after this one lands, since they rewrite the same requirement.

## Contract

The deltas below hold the contract: rust-archive "Done reaction" (added),
rust-loop "Event delivery" (modified: delivery ends for a change whose
folder a reaction moved, with the scenario "Reaction moves the change"),
and rust-core "Rust rebuild decisions" (modified: ADR 031 names two more
checks).

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-archive/spec.md`: ADDED "Done reaction".
- `specs/rust-loop/spec.md`: MODIFIED "Event delivery".
- `specs/rust-core/spec.md`: MODIFIED "Rust rebuild decisions".

Three tasks, and no file is shared between them. Task 2 needs task 1:
without it, delivery writes its cursor into the folder the archive just
moved and so makes that folder again.
