---
title: "ADR 032 decides how the Rust loop runs: threads, waking and supervision"
depends_on: []
verify: sh scripts/verify-rust.sh
check: node --import tsx --import ./tests/git-test-env.ts --test tests/rust-adrs.test.ts
features:
  reads: [rust-loop, rust-harnesses, rust-config, watcher-and-harness, cli-foundation, spec-lint-and-approve]
---
## Goal

ADR 031 says what one loop pass does; nothing yet says how the loop runs.
Before the first lane, waking or supervision code is written, this change
accepts ADR 032, Rust loop runtime, so those items share one shape and the
sync/async line is drawn before the server needs it.

ADR 032 decides, from the Notion "Loop design brief (2026-10-24)" sections
"Runtime" and Q6: synchronous core, kernels, features and loop, with one OS
thread per running change; async only at the server's edge through
`spawn_blocking`, revisited only on measured need; a supervision tree where
the watch service supervises the loop, the loop its lanes and a lane its
process groups, with tasks outliving a loop restart through pid records;
waking by the `notify` crate, a 30-second poll from config and exact timer
deadlines; reaping only what records name; and which parts of ADR 012 carry
over to the Rust watch service and which it replaces.

The ADR text is written in this change folder as
`adr/032-rust-loop-runtime.md`, so the human reviews the decision itself at
approve. The task copies it into `decisions/`, links it from the index and
adds its row to the Rust ADR test.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy and every workspace test,
corpus tests included. The specs kernel's live decisions corpus and the link
gates corpus read `decisions/`, so they prove ADR 032 parses, validates and
leaves no broken link. The `check` runs `tests/rust-adrs.test.ts`, which
proves ADR 032 is accepted for group `rust`, names its check, and is linked
from the index exactly once.

## Non-goals

- Any Rust or TypeScript code, including the loop, lanes and the Rust watch
  service. Each piece is a queue item that ADR 032's Enforcement names.
- The server's own runtime beyond the `spawn_blocking` boundary.
- Adding `notify` to the workspace; the waking item adds it.
- Changing ADR 012 or the TypeScript watch service.

## Surface

- Added: ADR 032, Rust loop runtime (`decisions/032-rust-loop-runtime.md`), and its line in `decisions/README.md`.

## Decisions

- ADR 006: the loop does every deterministic step itself; supervision and reaping need no agent and no human.
- ADR 007: each child the loop starts still gets only its role's environment; a process group changes how it is killed, not what it sees.
- ADR 014: the server runs the same command functions through `spawn_blocking`, so every command keeps working locally.
- ADR 022: no crate below the server depends on an async runtime, and `notify` stays in the loop kernel.
- ADR 023: no Rust code changes.
- ADR 024: the new ADR applies to `group:rust` and names `tests/rust-adrs.test.ts` in its `checks`; its Enforcement section names the items that will enforce each other rule.
- ADR 025: wake signals carry no data; markers and `.jsonl` events stay the only truth.
- ADR 026: the specs kernel's decision corpus validates the new ADR in Rust.
- ADR 027: the scheduling rule bounds the lanes, one per running change.
- ADR 028: lanes run feature commands through `run_command`; the new ADR adds no method to the trait.
- ADR 029: the poll, stall time, hard caps, kill grace and watch service limits come from config; their keys come with their items.
- ADR 030: a pass delivers events as before; wake signals only start passes.
- ADR 031: the new ADR is the runtime its pass step 5 defers to, and reaping is its step 1 housekeeping.

## Assumptions

- Approving this change accepts ADR 032 as written in `adr/032-rust-loop-runtime.md`, including its acceptance line dated 2026-10-27. Edit that file before approving if any decision should read differently, or if you approve on another date.
- Details the brief left open are mine: a lane is one thread per running change (not per task); a lane reports only "finished" or "failed" over a channel; a panicking lane fails only its change; `notify` watches `openspec/` and each running worktree's `.run/`; the new-build check reads the installed `osq` binary, so ADR 012's build-settle wait goes away.
- The Enforcement section names five items that are not queued yet: `rust-async-runtime-gate`, `rust-loop-wake`, `rust-loop-supervise`, `rust-loop-reap` and `rust-watch-service`. Queue them, or rename them in the ADR before approving.
- ADR 032's `checks` names only `tests/rust-adrs.test.ts`, because a check file must exist when the ADR is accepted.
- Once ADR 032 is in `decisions/`, every Rust change's lint asks for an `ADR 032:` line under Decisions. Changes already planned, such as 355, 356 and 364, pass lint without it; approve them before this change lands, or add the line.

## Contract

The delta below holds the contract: rust-core "Rust rebuild decisions" with
the ADR 032 row.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-core/spec.md`: MODIFIED "Rust rebuild decisions" (ADR 032 and its row, scenarios kept).

The change folder holds `adr/032-rust-loop-runtime.md`, which task 1 copies
byte for byte. No file is shared between tasks.
