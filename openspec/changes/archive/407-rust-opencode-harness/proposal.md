---
title: Rust osq runs its executor on opencode
depends_on: ["406"]
verify: sh scripts/verify-rust.sh
features:
  reads: [rust-runners, rust-init, rust-doctor, watcher-and-harness]
---
## Goal

Rust osq can start only pi, while osq's own `osq.toml` names opencode as the
executor, because osq's work runs on the opencode-go quota. After the switch
to Rust every task would be refused. This change adds opencode to the
harnesses kernel and lets the run feature start it, so the switch keeps the
executor osq uses today.

The adapter follows TypeScript's `src/harness/opencode/opencode.ts`, checked
against a real run of opencode 2.0.18 on 2026-12-23. That run showed three
things TypeScript misses, and Rust does better:

- The shell tool is named `shell`, so its commands get a readable summary.
- A completed `edit` or `write` names its file, so it gives a `file_changed`
  event, as pi's does.
- A failed start, such as a missing agent, is only an `error` line on
  stdout, so its message becomes the exit's error.

Rust osq also learns to read the `trial_conflict` event. TypeScript's watcher
wrote one into this change's own events on 2026-12-23, and Rust refuses a
change folder with an event it does not know. That made every verify of this
change fail, and would stop Rust osq from reading this change after the switch.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines. The new tests
prove each scenario on the captured stream and on fake opencode programs, so
no model, key or network is needed. The real-opencode test returns at once
unless `OSQ_OPENCODE_INTEGRATION=1`.

## Non-goals

- opencode as the headless planner of `osq plan --run` and autopilot, which stay pi only, or as the validator.
- Other harnesses: claude, codex and agy.
- Writing `.opencode/agent/osq-coder.md` from Rust `init`. osq's repository already holds it.
- A version preflight before a run. `osq doctor` already checks opencode's program and version.
- Showing the exit's error in the dead marker, which pi's runs do not do either.
- Attaching files to the prompt, as TypeScript does. The prompt names them.

## Surface

- Added: `[opencode]` `variant` in `osq.toml` (config key).
- Changed: `osq run` accepts the executor harness `opencode`, and its refusal of any other reads `Rust run supports only the pi and opencode harnesses, not <harness>`.

## Decisions

- ADR 022: opencode lives in the harnesses kernel behind the runners kernel's `Harness` port. The run feature only picks it.
- ADR 023: arguments, stream translation and the session remainder are pure functions. Only `OpencodeHarness` starts programs.
- ADR 024: every public function names its `Implements:` and every test its `Covers:`.
- ADR 025: no stored format changes. Core gains the variant for `trial_conflict`, which TypeScript already writes; the harness's events are the ones core has.
- ADR 026: no OpenSpec work.
- ADR 027: unchanged. Scheduling does not depend on the harness.
- ADR 028: no command or feature is added.
- ADR 029: `opencode.variant` is read in the config kernel with its strict key check. The model stays in `executor.model`.
- ADR 030: no reaction is added.
- ADR 031: unchanged. The loop starts `run` as before.
- ADR 032: the program is detached, recorded and followed as pi is, so a task survives a restart of osq. The export after it is one bounded process.
- ADR 033: unchanged. Autopilot's planner stays pi.
- ADR 034: no server work. opencode starts from a kernel crate and the run feature only picks it, so both stay on their side of its layers.

## Assumptions

- Autopilot (404) still needs a `[planner]` table that names pi. Its tasks can run on opencode after this change.
- When the opencode-go quota runs out, opencode reports `provider.quota` or one of the limit texts pi knows. The first name comes from opencode 2.0.18's own program text; no exhausted account was tested.
- 407 depends on 406 because 405 and 406 change the same config, template and run files, and the "Own repository config" delta here holds 405's text.
- 406 landed on main while 407 ran, so main now holds the 406 text this change was built on. The merge with main changes none of the files tasks 1 to 4 wrote, and those tasks stay done.
- The own-config task passed its verify but the change died three times because Rust could not read the `trial_conflict` line. The watcher runs tasks by number, so the fix is now task 5 and the own-config work is task 6. Task 5's earlier attempts are about that config work.
- A task whose agent file is missing dies as `crashed`, since opencode refuses to run.

## Contract

The deltas below hold the contract.

## Human steps

### Before approval

None

### After landing

- To try the real program once: `OSQ_OPENCODE_INTEGRATION=1 OSQ_OPENCODE_MODEL=opencode-go/deepseek-v4.1-flash cargo test -p osq-kernel-harnesses --test real_opencode_run -- --ignored`.

## Delta

- `specs/rust-harnesses/spec.md`: ADDED "Opencode arguments", "Opencode binary", "Opencode stream events", "Opencode session remainder" and "Opencode harness".
- `specs/rust-config/spec.md`: MODIFIED "Harness settings" (the `variant` key) and "Own repository config" (the executor model and variant, on 405's text), their scenarios kept.
- `specs/rust-core/spec.md`: MODIFIED "Event types" (`trial_conflict`), its scenarios kept and "Trial conflict event lines" added.
- `specs/rust-run/spec.md`: ADDED "Executor harness"; MODIFIED "Run refusals" and "Executor start", their scenarios kept.
- `fixtures/`: the captured stream and session export task 1 copies.

Shared files: `crates/kernel/harnesses/src/lib.rs` and
`crates/kernel/harnesses/src/opencode.rs`, owned by task 1 and extended by
task 3.
