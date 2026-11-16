# osq queue

The remaining work on osq itself, as an osq brief queue.

Each item's body becomes that change's `brief.md` word for word. Drive the run with `osq plan --next`, then plan the change in a Claude Code session, review it, and `osq approve`.

Landed items are taken out of this file. Each one's text is kept as `brief.md` in its archived change folder, and each finished queue has a summary in Notion under OSQ > Archive. The latest queues drove 370 to 392; earlier queues drove 354 to 383, 319 to 353, 237 to 318, 220 to 236, 189 to 197, 166 to 188, 156 to 165, 145 to 155, 136 to 144, 132 to 135 and 103 to 131.

This queue serves the Rust rewrite, which is designed by hand in Notion (OSQ > Roadmap, with its roadmap database) and built in this repository. Core, every kernel and every command a human runs daily have landed, and so has the Rust loop: `osq watch` (383) with the reactions ADR 031 names (archive, retry, conflicts, land), the archive's verify, the dependency gate, missing worktrees and osq's own `osq.toml` (384 to 391). New behaviour is built in Rust only; TypeScript keeps today's behaviour until Rust replaces it. What is left here is the bare `osq` command and three items that keep the workspace checked and its verify fast. The validator gate, the steering planner, autopilot and the server wait.

Items run in parallel. The watcher runs up to `maxConcurrency` approved changes at once when their scopes do not overlap, so an item's `Depends on` line names only what it really needs. Each Rust item works in its own crate where it can. Items in one crate share scope, so the watcher runs them one after another whatever their `Depends on` line says; today that is the two that edit the root `Cargo.toml` and `scripts/verify-rust.sh`. Since 262 land rebuilds a conflicting `Cargo.lock`, so tasks do not scope it. Land each change as it archives.

osq reads only the `## [slug]` items below. Everything above the first item is for people.

## [rust-cli-bare-inbox] osq-rs with no command shows the inbox

Depends on: nothing

### Goal

TypeScript's `osq` with no command shows what needs the human, which is the first thing its help tells a new user to run. `osq-rs` with no command prints the help instead, so the daily entry point differs between the two.

### Context

As of 2026-11-11:

- `src/cli/index.ts` runs the inbox for a bare `osq`, with `--json` passed through, and prints `Run osq with no command first: it shows what needs you.` at the top of its help.
- rust-cli `run_cli` gives the top-level help for no arguments. Rust `inbox` and `inbox --json` exist (270, 333).

### Requirements

- `osq-rs` with no argument, or with `--json` alone, runs the `inbox` command through `run_command` and prints what it gives.
- `--help` and `-h` still print the help, which starts with TypeScript's line about running osq with no command.
- The CLI reference JSON is unchanged.

### Non-goals

- Renaming the binary to `osq`; the switch does that.

## [rust-crate-layer-gates] The Rust linter fails a crate that depends across its layer or does not inherit the workspace lints

Depends on: nothing

### Goal

Two rules the Rust ADRs promise a gate for hold only by habit. Cargo accepts a feature that depends on a feature, and a crate without `[lints] workspace = true` escapes every lint silently. With the loop landing changes by itself, both need a gate.

### Context

As of 2026-11-11 (Notion: Rust setup review, November 2026, finding 1):

- ADR 022: a crate depends only on layers below it, `apps`, `features`, `kernel`, `core`; a feature never depends on a feature, and `core` on nothing in the workspace. Only `crates/kernel/loop/tests/loop_dependencies.rs` checks any of it, for the loop alone.
- ADR 023: every crate inherits the workspace lints and loosens none.
- The linter kernel already reads the workspace for its corpus gates, such as the async runtime gate (374).

### Requirements

- A rust-linter gate reads every workspace member's manifest and gives one finding for each dependency on a crate of the same or a higher layer, a kernel crate depending on a kernel crate being allowed, and one for each crate whose manifest lacks `[lints] workspace = true`.
- A corpus test runs it on this workspace and passes; fast tests run it on fixture manifests for each finding.
- ADRs 022 and 023 name the tests in their checks.

### Non-goals

- The one-public-item rule for feature crates.
- cargo-deny.

## [rust-workspace-build-settings] The Rust workspace builds with line-table debug info, a locked lock file and no unused settings

Depends on: nothing

### Goal

The `target` folder is 49 GB because 425 test binaries each carry full debug info, verify rewrites a stale `Cargo.lock` instead of failing, and the manifest claims a Rust version nothing builds on. Small settings fix each.

### Context

As of 2026-11-11 (Notion: Rust setup review, November 2026, findings 3 and 6):

- The root `Cargo.toml` has no `[profile]` section. `rust-toolchain.toml` pins 1.99.1 while `rust-version` says 1.89. `insta` is a workspace dependency no crate uses, and the report crate has an empty `[dev-dependencies]` table.
- The cargo calls in `scripts/verify-rust.sh` do not pass `--locked`. Land rebuilds a conflicting `Cargo.lock` (262), and a task that changes a manifest changes the lock with it (235).

### Requirements

- `[profile.dev]` sets `debug = "line-tables-only"`, and backtraces in test failures still name file and line.
- Every cargo call in `scripts/verify-rust.sh` and the Rust CI workflow that builds or tests passes `--locked`, and a test proves verify fails on a lock file that does not match the manifests.
- `rust-version` equals the pinned toolchain, with a test that keeps them equal; the unused `insta` entry and the empty table are removed.

### Non-goals

- cargo-nextest; `rust-nextest-verify` adds it.
- Cleaning the existing `target` folder; a human runs `cargo clean` once.

## [rust-nextest-verify] Rust verify runs its tests with cargo-nextest

Depends on: rust-workspace-build-settings

### Goal

About 180 of verify's 234 seconds is `cargo test` running 425 test binaries one after another, and every task and every archive pays it. cargo-nextest runs them in parallel, ADR 022 already names it, and cargo-mutants can use it too.

### Context

As of 2026-11-11 (Notion: Rust setup review, November 2026, finding 2):

- `scripts/verify-rust.sh` runs the tests with `cargo test`, corpus tests included, and the mutation check with cargo-mutants on the lines in `OSQ_DIFF`. CI runs the same script.
- cargo-nextest is not installed on the machine that runs `osq watch`, on the server clone or in CI. The script already refuses a cargo other than the pinned toolchain's.
- nextest does not run doctests, and it runs each test in its own process, so tests that share a scratch folder by name must not collide.

### Requirements

- `scripts/verify-rust.sh` runs the tests with cargo-nextest, the ignored corpus tests included, and doctests with `cargo test --doc`; cargo-mutants uses nextest as its test tool.
- A missing or older cargo-nextest fails verify with one line saying how to install the pinned version; CI installs that version.
- The whole suite passes under nextest, and the plan lists every test that had to change because it shared state with another.
- Installing cargo-nextest where `osq watch` and the server run is a human step before approval.

### Non-goals

- cargo-deny.
- Changing what the tests check.
