---
title: Rust osq plan --next refuses only the items an active failure really blocks
depends_on: []
verify: sh scripts/verify-rust.sh
features:
  reads: [rust-core, rust-config, rust-vcs]
---
## Goal

One failing change should not stop everyone's planning. Today any dead or
regressed task anywhere refuses every Rust `osq plan --next`, so lanes or
teams sharing a repository wait on each other's failures. After this change
a failure refuses only the queue items that need its change, directly or
through other items, and the planning prompt lists every other active
failure under `## Active failures`. A failure that shows the default
branch's own verify is red still refuses every item, because every change
starts from that branch. 342 is the case to cover: its change verify failed
on a corpus test outside its scope, and its last death was `blocked`.

Two gaps stand in the way, and this change closes both:

- Rust has no `osq plan --next <slug>`, which TypeScript has had since 313.
  It is ported with TypeScript's refusals, and follows the same failure
  rule.
- Rust `queue` and `plan --next` list only the checkout's change folders.
  With `vcs.enabled`, an approved, running or dead change lives only in its
  osq worktree, so Rust saw such an item as `unplanned` and could plan it a
  second time, and it never saw that worktree's failures. They now read
  every tree, as TypeScript's `listChanges` does, and an archived item that
  has not landed is `archived`, as in TypeScript.

## Verify

`sh scripts/verify-rust.sh`: the format check, clippy, every Rust test
including the new storage, queue and plan tests, and the mutation check on
the lines this change touches.

## Non-goals

- The TypeScript `osq plan --next`; it keeps its global refusal until Rust
  replaces it.
- Telling languages apart for a red default branch.
- Overlap checks at planning time; approve owns them.
- Running any verify at planning time. The red-branch check reads only
  what the failing change already recorded.
- The budget gates and `--run` / `--session`.

## Surface

- Added: `osq plan --next <slug>` in Rust, with TypeScript's refusals `Queue item "<slug>" is not in the queue.`, `Queue item "<slug>" already has change <id> (<state>).` and `Queue item "<slug>" is waiting on <slugs>.`
- Changed: Rust `osq plan --next` refuses with `Queue planning is blocked by active failures:` only for items that need a failing change.
- Added: Rust refusal `Queue planning is blocked by a red default branch:`, naming the failures that show it.
- Added: plan prompt section `## Active failures`.
- Changed: with `vcs.enabled`, Rust `osq queue` and `osq plan --next` read changes in osq worktrees and stacked approvals, and show the state `archived` for an item archived but not landed.
- Changed: the Rust `plan` usage reads `--next [<slug>] [--replan] [--print] | <id> [--print] | <name> --brief <file> [--print]`.

## Decisions

ADR 022: the plan feature reads marker outputs only through storage (`read_dead_output`, `read_retry_context`) and calls no other feature.
ADR 023: the red-branch check, the dependency walk and the path reading are small named pure functions under thin orchestrators, each with a doc comment.
ADR 024: each new public function ends with `Implements: <capability>/<requirement>`, and each new test names `Covers: <capability>/<scenario>`.
ADR 025: no file format changes, and no new marker or event.
ADR 026: no OpenSpec parsing changes; task files' `scope` is read through the snapshot rust-storage already parses.
ADR 027: no scheduling change; task 2 and task 3 share plan files and run one after the other.
ADR 028: every new refusal is a `FeatureError::failed` for the command `plan` or `queue`, and argument errors stay `FeatureError::usage`.
ADR 029: `queue` reads `vcs.enabled`, `vcs.defaultBranch`, `vcs.worktreeRoot` and `timeouts` through `load_config`, with TypeScript's defaults.
ADR 030: no feature events change.

## Assumptions

- The red-branch rule is deterministic: `baseline_red`, or a `change_verify_red` (also when a later death is `blocked`) whose recorded output names existing files, none of them in the change's scope. Over the archive it marks 9 of 22 `change_verify_red` markers: 342 (a real red main), 4 flaky tests outside scope (312, 347 twice, 306), and about 4 where a change broke another file's test (147, 153 twice, 154, 313). Those over-blocks behave as planning does today until a retry.
- Output paths are checked against the project root `plan` runs in, and absolute paths are dropped, so a file that exists only in the failing change's worktree never counts. Files a change creates are in its scope anyway.
- A failure whose change names a queue item no other item needs, or an item no longer in the queue, blocks nothing; it is listed under `## Active failures`.
- A regressed target never shows a red default branch.
- This repository has no `osq.toml` yet, so Rust osq reads `vcs.enabled` as false here; the worktree reading matters once Rust reads a config with vcs on.
- `queue` now reads git when `vcs.enabled` is true, as TypeScript does, so a git error fails it.

## Contract

The deltas below hold the contract: rust-plan "Red default branch",
"Active failures section" and "Named next item", and the changed "Next
queue item", "Plan prompt", "Plan arguments", "Plan feature", "Queue
associations" and "Queue states"; and rust-storage "Dead marker output".

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-storage/spec.md`: ADDED "Dead marker output".
- `specs/rust-plan/spec.md`: ADDED "Red default branch", "Active failures section" and "Named next item"; MODIFIED "Plan feature", "Queue associations", "Queue states", "Plan arguments", "Next queue item" and "Plan prompt".

Tasks 2 and 3 share `crates/features/plan/src/next.rs`; task 3 runs after
task 2 and scopes it too.
