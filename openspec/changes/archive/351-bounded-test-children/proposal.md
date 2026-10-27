---
title: Test commands that ignore signals always end on their own
depends_on: ["350"]
verify: node -e "const {execSync}=require('node:child_process');for (const c of ['pnpm verify','sh scripts/verify-rust.sh']) execSync(c,{stdio:'inherit'})"
features:
  reads: [rust-linter, watcher-and-harness, cli-foundation, spec-lint-and-approve, status-inspection, traceability]
---
## Goal

On 2026-10-24 a `trap '' TERM; ... while :; do :; done` test child had run
for nearly three days at 95% CPU, orphaned under init. `run_verify` starts
its command in its own process group, so when cargo-mutants kills a test, or
a mutant breaks the kill, nothing ever stops such a child. This change makes
every test child end on its own within seconds: a check in each language's
verify fails on a child command that never ends, and every test that holds
one today is rewritten with a bounded child that proves the same behaviour.

## Verify

The verify runs `pnpm verify`, then `sh scripts/verify-rust.sh`. Together
they prove both scanners' tables, the Rust workspace scan, that no Rust test
file and no file under `tests/` holds an unbounded child, and that every
rewritten test still passes.

## Non-goals

- Killing leaked processes; `stray-process-report` reports them, and the Rust watcher will reap them.
- Changing how `run_verify` or the TypeScript runner kill process groups.
- The `yes` command: as text it cannot be told from the data `"yes"` in many tests, and its one use pipes into `head`.
- `for (;;)` and `while (true)`: in `tests/` they are in-process loops, not children.

## Surface

- Added: the rule that a test's child processes end on their own within seconds, in the Rust and TypeScript test rules of `AGENTS.md`.

## Decisions

- ADR 016: the TypeScript check is a test-suite rule like the line budget, a helper and a test in `tests/`, with its requirement in watcher-and-harness next to "Source module line budget enforcement".
- ADR 002: archive merges the two ADDED deltas as usual; nothing in the merge changes.
- ADR 010: the validator is untouched; only test files and their children change.
- ADR 012: the watch service is untouched; `tests/watch-background.test.ts` keeps proving its stop wait, now with a child that ends on its own.
- ADR 018: no steering planner change.
- ADR 019: no tapped planner change.
- ADR 021: no autopilot change.
- ADR 017: each language checks its own tests; neither check reads the other's tree.
- ADR 022: the Rust scan is a pure function in the linter kernel next to the Node-spawn and mutant-skip scans, reached by a corpus test.
- ADR 023: each item has a doc comment and the scan is small named functions.
- ADR 024: the new code carries `Implements:` and `Covers:` tags and passes the mutation gate.
- ADR 025: the TypeScript and Rust checks use the same forms and order, so they agree.
- ADR 026: the scan reads test files, not specs.
- ADR 027: no scheduling change.
- ADR 028: no feature or command changes.
- ADR 029: no config key; the forms are fixed in the rule, like the Node program names.
- ADR 030: no event is appended or read.

## Assumptions

- Today's hits are two in Rust, the trap test in `crates/kernel/harnesses/tests/verify_command.rs` and the `hang` mode of `crates/features/run/tests/fixtures/fake-pi/run.sh`, and fourteen `setInterval(() => {}, 1000)` keep-alives in thirteen files under `tests/`. Each becomes a child that ends within ten seconds, which outlasts every timeout those tests wait for.
- A JSON golden in `crates/kernel/storage/tests/golden/` quotes `setInterval(() => {}, 1000)` as data; scanning only code and script file names leaves it alone.
- This change depends on 350 because both add a scan to `crates/kernel/linter/src/` and its `lib.rs`, and both edit `AGENTS.md`.
- The rewritten tests belong to many capabilities; their requirements do not change, so lint warns once per file about a missing delta.

## Contract

### Requirement: Bounded test children

See `specs/rust-linter/spec.md` and `specs/watcher-and-harness/spec.md`.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-linter/spec.md`: ADDED "Unbounded test children", "Workspace test children" and "Test children end on their own".
- `specs/watcher-and-harness/spec.md`: ADDED "Bounded test children".
- No file is shared between tasks.
