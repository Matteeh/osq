# osq queue

The remaining work on osq itself, as an osq brief queue.

Each item's body becomes that change's `brief.md` word for word. Drive the run with `osq plan --next`, then plan the change in a Claude Code session, review it, and `osq approve`.

Landed items are taken out of this file. Each one's text is kept as `brief.md` in its archived change folder, and each finished queue has a summary in Notion under OSQ > Archive. The latest queues drove 370 to 395; earlier queues drove 354 to 383, 319 to 353, 237 to 318, 220 to 236, 189 to 197, 166 to 188, 156 to 165, 145 to 155, 136 to 144, 132 to 135 and 103 to 131.

This queue serves the Rust rewrite, which is designed by hand in Notion (OSQ > Roadmap, with its roadmap database) and built in this repository. Core, every kernel and every command a human runs daily have landed, and so has the Rust loop: `osq watch` (383) with the reactions ADR 031 names (archive, retry, conflicts, land), the archive's verify, the dependency gate, missing worktrees and osq's own `osq.toml` (384 to 391). New behaviour is built in Rust only; TypeScript keeps today's behaviour until Rust replaces it. What is left here is one item that makes the workspace verify fast; the bare `osq` command, the crate layer gate and the build settings landed as 393 to 395. The validator gate, the steering planner, autopilot and the server wait.

Items run in parallel. The watcher runs up to `maxConcurrency` approved changes at once when their scopes do not overlap, so an item's `Depends on` line names only what it really needs. Each Rust item works in its own crate where it can. Items in one crate share scope, so the watcher runs them one after another whatever their `Depends on` line says. Since 262 land rebuilds a conflicting `Cargo.lock`, so tasks do not scope it. Land each change as it archives.

osq reads only the `## [slug]` items below. Everything above the first item is for people.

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
