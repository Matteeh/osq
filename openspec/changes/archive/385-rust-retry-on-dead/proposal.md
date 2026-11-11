---
title: The Rust retry feature retries a dead task by itself when a fresh run could fix it
depends_on: []
verify: sh scripts/verify-rust.sh
features:
  reads: [rust-loop, rust-storage, rust-core, rust-run, watcher-and-harness]
---
## Goal

A task that dies in the Rust loop stays dead until a human runs `osq retry`.
TypeScript's watcher spends one automatic attempt on a death a fresh run can
plausibly fix, which is what lets a queue run overnight. ADR 031 makes that
the retry feature's reaction to `dead`: for an eligible reason and within
the budget it retries the task with `automatic` true, it marks a task that
failed the same way twice as stuck, and it gives a provider outage its own
budget and a wait the loop reads as a hold.

## Verify

`sh scripts/verify-rust.sh`

It runs the Rust format check, clippy, every workspace test and the mutation
check on the lines the change touches. The config kernel's new
`config_gate_retries.rs` proves the three new gate keys, init's
`config_template.rs` and new `config_template_gates.rs` prove the template
still parses to the defaults and lists the keys, and
the retry feature's new `retry_dead.rs`, `retry_provider.rs` and
`retry_stuck.rs` prove every row of "Dead reaction", "Provider retry" and
"Stuck tasks" on scratch change folders.

## Non-goals

- Retrying from the dead attempt's patch.
- Reopening tasks after a conflict; `rust-conflict-reaction` does that.
- Computing a fingerprint for a dead marker that stores none, and storing one when Rust `osq run` writes a dead marker.
- Making Rust `osq run` kill a task as `provider_unavailable`; no Rust code does yet.
- A log line for a retried or stuck task; `osq watch` logs reaction failures only.
- TypeScript's watcher.

## Surface

- Added: `gates.autoRetries`, `gates.providerRetries` and `gates.providerRetryDelaySeconds` (`osq.toml` keys, defaults 1, 3 and 300).
- Changed: under the Rust loop a dead task with an eligible reason is retried by itself, its `retry` event holding `automatic` true.
- Changed: under the Rust loop a task that fails twice with the same stored fingerprint gets `stuck: true` in its dead marker and a `stuck` event.
- Changed: a retried `provider_unavailable` death writes `.run/paused.md` until its wait is over, so the inbox shows the project paused with `provider unavailable`.

## Decisions

- ADR 006: the decision is deterministic and derived from the files; no model is asked.
- ADR 022: the retry feature reads the dead marker, the task's event stream and the manifest itself and calls no other feature; the pause is a file the loop reads.
- ADR 023: eligibility, the budgets, the stuck rule and the pause are small named functions under one `dead` module.
- ADR 024: new code is tagged `Implements: rust-retry/dead-reaction`, `rust-retry/provider-retry`, `rust-retry/stuck-tasks` or `rust-config/gate-settings`, and each test names its `Covers:` scenario.
- ADR 025: the `retry` event with `automatic`, the `stuck` event and `.run/paused.md` keep TypeScript's format.
- ADR 026: no spec parsing changes.
- ADR 027: no scheduling changes; the retried task starts by the same rule.
- ADR 028: `RetryFeature` keeps its one command; only `reacts_to` and `react` grow.
- ADR 029: the three keys are read in the config kernel with TypeScript's defaults and typed errors.
- ADR 030: the reaction is safe to rerun: it decides from the files, and a retried task has no active marker left.
- ADR 031: automatic retry is the retry feature's reaction to `dead`, and the provider wait is a hold that reaction writes; the loop gains no step.
- ADR 032: the reaction is synchronous and sets no timer; the loop wakes at the pause's `until`.

## Assumptions

- How the loop learns the provider deadline: the reaction retries a `provider_unavailable` death at once and writes the usage-pause record `.run/paused.md` until the death's time plus `providerRetryDelaySeconds`. The loop already holds every start while a pause is ahead and wakes at its `until`. This holds every change's starts for the wait, where TypeScript delays only the dead task; a provider that is down fails every task, so holding all of them is the cheaper behaviour.
- A fingerprint is only the `fingerprint` a dead marker stores. Rust `osq run` stores none yet and nothing here computes one, so the stuck rule acts only on markers TypeScript wrote until a follow-up item gives Rust dead markers a fingerprint. With `autoRetries` 1 the budget alone already stops a second automatic attempt; the stuck rule matters after a manual retry.
- A stuck marker gains one line, `stuck: true`, before its frontmatter closes, where TypeScript writes the whole frontmatter again with its YAML library. The data is the same and every other byte is kept.
- A refusal by the retry itself, such as a plan edited since its approval, fails the reaction and is delivered again each pass until it passes, where TypeScript logs a warning each cycle.
- 384 and this change touch different crates and can run side by side; `rust-conflict-reaction` waits for this one.

## Contract

The deltas below hold the contract: rust-config "Gate settings" (modified:
three more keys and the scenario "Retry gate values"), rust-init "Init
config file" (modified: the scenario "Config template lists the gates"),
and rust-retry "Dead
reaction", "Provider retry" and "Stuck tasks" (added) and "Approval
reaction" (modified: `reacts_to` also gives `EventKind::Dead`).

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-config/spec.md`: MODIFIED "Gate settings".
- `specs/rust-init/spec.md`: MODIFIED "Init config file".
- `specs/rust-retry/spec.md`: ADDED "Dead reaction", "Provider retry" and "Stuck tasks"; MODIFIED "Approval reaction".

Three tasks. Task 1 also lists the new keys in init's
`crates/features/init/src/osq.toml`. Task 3 extends files task
2 creates: `crates/features/retry/src/retry/dead.rs` and files under
`crates/features/retry/src/retry/dead/`. Both tasks scope them, so the
watcher recertifies task 2 by itself.
