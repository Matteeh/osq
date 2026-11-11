---
title: The Rust loop lands an archived change whose land mode is auto
depends_on: []
verify: sh scripts/verify-rust.sh
check: node --import tsx --import ./tests/git-test-env.ts --test tests/rust-adrs.test.ts
features:
  reads: [rust-land, rust-vcs, rust-storage, rust-specs, rust-config, rust-watch, cli-foundation, spec-lint-and-approve]
---
## Goal

A change the Rust loop archives waits for a human to run `osq land`, even
when its plan says it may land by itself. The brief asked for land's
reaction to `archived`, as ADR 031 section 5 says. That cannot work: no
Rust code writes an `archived` event, and ADR 030 delivers events only to
active changes. Decided with the human on 2026-11-11: landing becomes a
scheduled start. Each pass, the loop starts `land <id>` on a lane for the
first archived `auto` change that has not landed, has no recorded stop,
waits on no unlanded change and was not already tried on its current
commits, one land at a time. ADR 031 is amended to say so.

## Verify

`sh scripts/verify-rust.sh`

It runs the Rust format check, clippy, every workspace test and the mutation
check on the lines the change touches. Core's new `land_schedule.rs` proves
the rule, and the loop kernel's new `land_candidates.rs` and `pass_land.rs`
prove the candidates and the land lane in real git repositories with osq
worktrees and a test `land` feature. The `check` runs the ADR test, which
proves ADR 031's amended checks exist.

## Non-goals

- Any change to the land feature; the lane runs today's `land <id>` command.
- Writing an `archived` event in Rust `osq archive`, and delivering events to archived changes.
- A ready-to-try card in the inbox for a `manual` change.
- Pushing to a remote; server mode owns that.
- Landing stacked changes; Rust `land` still refuses them.
- Archiving a finished change from the loop; `rust-archive-on-done` does that.

## Surface

- Changed: under the Rust loop, `osq watch` lands an archived change whose land mode is `auto` by itself; its log shows `started: <folder>`, then `lane finished: <folder>` or `lane failed: <folder>: land failed: <message>`.
- Changed: ADR 031 sections 1, 2 and 5 say an `auto` change lands as a scheduled start.

## Decisions

- ADR 003: the lane runs `osq land`, which alone writes the default branch; approving an `auto` change is the human's agreement to that land (ADR 031 section 5).
- ADR 006: which change lands is a deterministic rule over files and commits.
- ADR 022: the loop kernel calls no feature crate; the lane runs `land` through `run_command` and the registry.
- ADR 023: the rule is a pure function in core, the candidates one reader in the loop kernel, and the start a small step of the pass.
- ADR 024: new code is tagged `Implements: rust-core/land-schedule`, `rust-loop/land-candidates` or `rust-loop/land-starts`, and each test names its `Covers:` scenario.
- ADR 025: nothing new is written to disk; what the loop remembers about a tried land is in memory and rebuilt by trying once after a restart.
- ADR 026: the land mode and dependencies are read with the specs kernel.
- ADR 027: the land rule sits in core beside the start rule, and changes land one at a time.
- ADR 028: `land` is called as the command its feature lists.
- ADR 029: the default mode is `land.default` from the config kernel; no new key.
- ADR 030: no reaction is added, and nothing is delivered to an archived change.
- Departs from ADR 031: section 5 makes landing land's reaction to `archived`; this change makes it a scheduled start and amends sections 1, 2 and 5, as decided with the human on 2026-11-11.
- ADR 032: a land runs on its own thread, like a task lane, and reports once.

## Assumptions

- Land order is the folders' id order. Rust `osq archive` writes no `archived` event, so there is no archive time to order by; `land` itself still refuses a change while an earlier-archived one that writes the same capability has not landed.
- A usage pause does not hold a land: landing spawns no model.
- A land that failed without a recorded stop is tried again only after the default branch or the change's branch moved, or after the loop restarts, so `osq watch` logs each failure once.
- A change stacked on an unlanded change waits; once its base lands, `land` refuses it as it does today, and the log says so once.
- A land on a lane beside running task lanes is as safe as a human running `osq land` while the loop runs.
- This change, 384 and 385 touch different crates and can run side by side.

## Contract

The deltas below hold the contract: rust-core "Land schedule" (added) and
"Rust rebuild decisions" (modified: ADR 031 names three more checks), and
rust-loop "Land candidates" and "Land starts" (added). "Land starts" extends
the schedule step of rust-loop "Loop pass" without rewording it.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-core/spec.md`: ADDED "Land schedule"; MODIFIED "Rust rebuild decisions".
- `specs/rust-loop/spec.md`: ADDED "Land candidates" and "Land starts".

Four tasks; no file is shared between them.
