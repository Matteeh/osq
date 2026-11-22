---
title: "ADR 033 decides how autopilot runs on the Rust loop"
depends_on: []
verify: sh scripts/verify-rust.sh
check: node --import tsx --import ./tests/git-test-env.ts --test tests/rust-adrs.test.ts
features:
  reads: [rust-loop, rust-plan, rust-approve, rust-retry, rust-config, rust-doctor, rust-inbox, watcher-and-harness, cli-foundation, spec-lint-and-approve]
---
## Goal

ADR 021 decides autopilot for the TypeScript watcher. Under it, one change
runs at a time and autopilot lands each change itself. The Rust loop already
runs changes in parallel (ADR 027), lands `auto` changes (386) and retries
dead tasks (385), and ADR 031 makes autopilot reactions plus one hold.
Before any Rust autopilot code is written, this change accepts ADR 033, Rust
autopilot, which amends ADR 021 for group `rust` with the decisions taken
with the human on 2026-11-21:

- parallel planning of eligible items;
- `osq queue approve` as the human gate;
- landing by land mode only;
- recovery through automatic retries, then a human;
- a planner that must be named in `osq.toml`;
- off by default.

The ADR text is written in this change folder as
`adr/033-rust-autopilot.md`, so the human reviews the decision itself at
approve. The task copies it into `decisions/`, links it from the index and
adds its row to the Rust ADR test.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy and every workspace test,
corpus tests included. The specs kernel's live decisions corpus and the link
gates corpus read `decisions/`, so they prove ADR 033 parses, validates and
leaves no broken link. The `check` runs `tests/rust-adrs.test.ts`, which
proves ADR 033 is accepted for group `rust`, names its check, and is linked
from the index exactly once.

## Non-goals

- Any Rust or TypeScript code. The headless planner, the queue approval and
  autopilot itself are the queue items `rust-plan-run`,
  `rust-queue-approve` and `rust-autopilot`.
- The steering planner of ADR 018 in Rust.
- Changing ADR 021 or the TypeScript autopilot.

## Surface

- Added: ADR 033, Rust autopilot (`decisions/033-rust-autopilot.md`), and its line in `decisions/README.md`.

## Decisions

- ADR 003: autopilot never runs git itself. It approves through `osq approve`'s code and never lands, so the default branch is written only through land, under the human's queue approval.
- ADR 006: the queue approval is the human's one tap. Autopilot removes taps, never gates.
- ADR 019: the headless planner autopilot starts is the planner ADR 019 decides.
- ADR 021: the new ADR amends it for group `rust` only. It departs from decisions 3 (parallel), 7 (no landing), 8 (no steering) and 9 (no stop record per item), and keeps 1, 2, 5, 6 and 10.
- ADR 022: approval stays in the approve feature as a reaction, and planning stays in the plan feature. No feature calls another.
- ADR 023: no Rust code changes.
- ADR 024: the new ADR applies to `group:rust` and names `tests/rust-adrs.test.ts` in its `checks`. Its Enforcement section names the items that will enforce each other rule.
- ADR 025: the queue approval record, `.run/autopilot.md` and `openspec/.run/autopilot-stop.md` keep the TypeScript formats.
- ADR 026: the specs kernel's decision corpus validates the new ADR in Rust.
- ADR 027: approved changes run by its rule. Autopilot adds no scheduling rule of its own for them.
- ADR 028: planner starts and the approve reaction run through `run_command`. The new ADR adds no trait method.
- ADR 029: `[autopilot]` with `enabled` and `maxPlanners` comes from `osq.toml`, and its keys come with `rust-autopilot`.
- ADR 030: the approve reaction is safe to rerun and is delivered at least once.
- ADR 031: planning is a scheduled start, as a land is since its 2026-11-11 amendment, and the queue-level stop is the hold its section 2 already reads.
- ADR 032: a planner start runs in its own lane thread, as a land does.

## Assumptions

- Approving this change accepts ADR 033 as written in `adr/033-rust-autopilot.md`. Edit that file before approving if any decision should read differently.
- One detail differs from the brief. The brief says a stopped item gets "one stop record". The ADR instead lets an item stop on its change's own state: a planner outcome that is not ready, or a dead change whose retries are spent. The inbox already shows that state with the one command that resumes it. `openspec/.run/autopilot-stop.md` stays only for stops that concern the whole queue. This avoids a new per-item file format next to the TypeScript one.
- Details the brief left open are mine:
  - planning is a scheduled start, not a reaction, because an unplanned item has no change to deliver an event to;
  - `autopilot.maxPlanners` bounds the planners that run at once;
  - an item is eligible only when every dependency has landed, not merely archived, so autopilot never approves a stacked change;
  - `rust-plan-run` adds the planner's outcome event that the approve reaction reads.
- ADR 033's `checks` names only `tests/rust-adrs.test.ts`, because a check file must exist when the ADR is accepted.
- Once ADR 033 is in `decisions/`, every Rust change's lint asks for an `ADR 033:` line under Decisions. No other change is planned right now.

## Contract

The delta below holds the contract: rust-core "Rust rebuild decisions" with
the ADR 033 row.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-core/spec.md`: MODIFIED "Rust rebuild decisions" (ADR 033 and its row, scenarios kept).

The change folder holds `adr/033-rust-autopilot.md`, which task 1 copies
byte for byte. No file is shared between tasks.
