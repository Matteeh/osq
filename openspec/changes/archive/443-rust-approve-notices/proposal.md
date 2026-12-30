---
title: A change's review says what to look at before approving
depends_on: ["438", "442"]
verify: sh scripts/verify-rust.sh
features:
  reads: []
---
## Goal

`osq approve`, `osq show` and the change's page name the risky parts of a plan,
so nobody approves them without seeing them. TypeScript osq did this. Since the
switch to Rust nothing does, and the dashboard's Approve button needs it: the
button waits until the red notices are opened.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines.

The code was tried on a throwaway copy of this repository on 2026-12-30, on top
of the landed 442. All 1,911 tests passed, and the notices equal TypeScript's
on every fixture, apart from the kinds "Assumptions" lists. The mutation check
tested 153 mutants and missed three, all in `declared_creates`. The scenario
"Declared capabilities" was added for them, and its test catches them.

## Non-goals

- `runsAfter`, which the brief asked for. It needs about 450 lines moved from the approve feature to a kernel crate, with their tests. The queue item `rust-runs-after` brings it; until then the page shows it as unknown, as today.
- `[notices]` in this repository's own `osq.toml`. The osq that runs here refuses a key it does not know, so its watcher would stop from the landing until the new build is installed. The queue item `own-rule-paths` adds it afterwards.
- Recording at approval which notices were given or opened. `rust-server-actions` needs that and decides it.
- Notices in `show --json`, and new kinds of notices.

## Surface

- Added: `osq approve` prints the red and amber notices of a plan before `Approved`.
- Added: `osq show` prints the notices of an unapproved change before its digest.
- Added: the change document's `review.notices`.
- Added: `[notices]` in `osq.toml`, with `maxShown`, `maxTasks`, `maxResolvedFiles` and `rulePaths`.

## Decisions

- ADR 022: the specs kernel decides the notices, since show and approve both need them; the limits are a core type, so that crate does not depend on the config.
- ADR 023: the facts come from the parsers lint uses.
- ADR 024: every new test carries its `Covers:` line.
- ADR 025: `[notices]` keeps TypeScript's key names and defaults.
- ADR 026: the notices are read by the specs kernel's own parser.
- ADR 027: unchanged.
- ADR 028: both features stay unit structs.
- ADR 029: `[notices]` is read last, with the shared table helpers.
- ADR 030: unchanged.
- ADR 031: unchanged.
- ADR 032: unchanged.
- ADR 033: unchanged.
- ADR 034: `review.notices` has the shape the dashboard reads today.
- ADR 035: notices are read from the files on every call; nothing new is stored.

## Assumptions

- Nine of the 13 kinds stay. Four go, judged on this project's 268 approved changes with notices: `uncovered_requirement` never came up and the link gate blocks it; `language_gap` never came up; `verify_starts_any` came up once; and changes with `plan_revised` halted about as often as all others.
- `assumptions` becomes grey. It came up on nearly every change, and was the only amber notice of 136, so "Nothing unusual" was almost never true.
- `osq approve` stays silent when all notices are grey, since `osq show` and the page still list them.

## Contract

The deltas below hold the contract.

## Human steps

None

## Delta

- `specs/rust-core/spec.md`: ADDED Notice limits.
- `specs/rust-config/spec.md`: ADDED Notice settings; MODIFIED Config file, Own repository config.
- `specs/rust-init/spec.md`: ADDED Init notice settings; MODIFIED Init server settings.
- `specs/rust-specs/spec.md`: ADDED Approval notices, Notice lines, ADR departures, Created capabilities, Resolved scope; MODIFIED Public API.
- `specs/rust-show/spec.md`: ADDED Show notices; MODIFIED Show text, Change document, Change document review.
- `specs/rust-approve/spec.md`: ADDED Notices at approval.

No two tasks share a file. `fixtures/` holds the goldens that change, and the
two scripts that printed them from TypeScript osq.
