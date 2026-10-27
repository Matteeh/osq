---
title: ADR 031 decides what the Rust loop does in one pass
depends_on: []
verify: sh scripts/verify-rust.sh
check: node --import tsx --import ./tests/git-test-env.ts --test tests/rust-adrs.test.ts
features:
  reads: [rust-loop, rust-run, rust-land, rust-agents, watcher-and-harness, cli-foundation, spec-lint-and-approve]
---
## Goal

The Rust loop is the last thing between osq and the switch to Rust. Its
design was agreed in a session on 2026-10-24 and 2026-10-25 and is written
down only on the Notion page "Loop design brief (2026-10-24)". This change
accepts ADR 031, Rust loop pass, so the design binds every loop item after
this one.

ADR 031 decides a thin loop on ADR 030's reactions: five kinds of automatic
action (schedule, gate, reaction, hold, housekeeping) and the order of one
pass; one writer per change through `.run/delivery.lock`, with the lock
recording its holder and a command waiting or refusing by who holds it; a
trial merge each pass, where a code conflict reopens the owning tasks and
any other conflict stops for planning; a `land: auto | manual` proposal key
with an optional `try:`; six agent hook points, where a gate agent writes
findings and osq's rule decides; and one scope-audit gate for done tasks.
It amends ADR 010 for group `rust`, so the Rust validator runs as a gate at
`before_land` by default.

The ADR text is written in this change folder as `adr/031-rust-loop-pass.md`,
so the human reviews the decision itself at approve. The task copies it into
`decisions/`, links it from the index, notes the amendment in ADR 010, and
adds its row to the Rust ADR test.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy and every workspace test,
corpus tests included. The specs kernel's live decisions corpus and the link
gates corpus read `decisions/`, so they prove ADR 031 parses, validates and
leaves no broken link. The `check` runs `tests/rust-adrs.test.ts`, which
proves ADR 031 is accepted for group `rust`, names its check, and is linked
from the index exactly once.

## Non-goals

- Any Rust or TypeScript code. Each piece is a queue item that ADR 031's
  Enforcement section names.
- Threads, async, waking, the poll and supervision; ADR 032,
  `rust-loop-runtime-adr`, decides those.
- Changing the TypeScript validator, watcher or autopilot.

## Surface

- Added: ADR 031, Rust loop pass (`decisions/031-rust-loop-pass.md`), and its line in `decisions/README.md`.
- Changed: ADR 010's Status section notes ADR 031's amendment for group `rust`.

## Decisions

- ADR 006: ADR 031 keeps "a gate blocks or is removed": a gate agent's findings become firm only through osq's rule, and a crashed agent blocks.
- ADR 010: amended for group `rust` only; ADR 031 lets config run the validator as a gate, by default at `before_land`, and ADR 010 still governs the TypeScript validator.
- ADR 022: the loop kernel schedules and delivers; features own their gates and reactions and still never call each other.
- ADR 023: no Rust code changes.
- ADR 024: ADR 031 applies to `group:rust` and names `tests/rust-adrs.test.ts` in its `checks`; its Enforcement section names the items that will enforce each other rule.
- ADR 025: ADR 031 is an ordinary decision file; the land mode is a new frontmatter key its own item adds.
- ADR 026: the specs kernel's decision corpus validates the new ADR in Rust.
- ADR 027: the schedule step of a pass is ADR 027's rule, with holds as its input.
- ADR 028: starts run feature commands; ADR 031 adds no method to the trait.
- ADR 029: the lock wait and the gate threshold come from config; their keys come with their items.
- ADR 030: reactions are the backbone; delivery's quiet skip of a held lock stays.

## Assumptions

- Approving this change accepts ADR 031 as written in `adr/031-rust-loop-pass.md`, including its acceptance line dated 2026-10-27. Edit that file before approving if any decision should read differently, or if you approve on another date.
- ADR 031 gives the Notion brief's answers as decisions. Two details are mine: a command-held lock waits "30 seconds by default, from config" (the brief says "about 30 s"), and an `auto` change lands as land's reaction to `archived`.
- The Rust validator becomes a gate by default before ADR 010's measurement (due 2026-11-15) has decided; the brief's Q4 chose this. Say so before approving if it should default to a reaction until the measurement.
- Amending ADR 010 adds one line to its Status section, as ADR 022 was amended by 345; its rule and frontmatter stay, since it applies only to TypeScript capabilities.
- ADR 031's `checks` names only `tests/rust-adrs.test.ts`, because a check file must exist when the ADR is accepted. The queue items its Enforcement section names add their tests.
- Once ADR 031 is in `decisions/`, every Rust change's lint asks for an `ADR 031:` line under Decisions. 358 already passes lint without it; approve 358 before this change lands, or add the line.

## Contract

The delta below holds the contract: rust-core "Rust rebuild decisions" with
the ADR 031 row.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-core/spec.md`: MODIFIED "Rust rebuild decisions" (ADR 031 and its row, scenarios kept).

The change folder holds `adr/031-rust-loop-pass.md`, which task 1 copies
byte for byte. No file is shared between tasks.
