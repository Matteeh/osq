# osq queue

The remaining work on osq itself, as an osq brief queue.

Each item's body becomes that change's `brief.md` word for word. Drive the run with `osq plan --next`, then plan the change in a Claude Code session, review it, and `osq approve`.

Landed items are taken out of this file. Each one's text is kept as `brief.md` in its archived change folder, and each finished queue has a summary in Notion under OSQ > Archive. The latest queues drove 370 to 396; earlier queues drove 354 to 383, 319 to 353, 237 to 318, 220 to 236, 189 to 197, 166 to 188, 156 to 165, 145 to 155, 136 to 144, 132 to 135 and 103 to 131.

This queue serves the Rust rewrite, which is designed by hand in Notion (OSQ > Roadmap, with its roadmap database) and built in this repository. Core, every kernel and every command a human runs daily have landed, and so has the Rust loop: `osq watch` (383) with the reactions ADR 031 names (archive, retry, conflicts, land), the archive's verify, the dependency gate, missing worktrees and osq's own `osq.toml` (384 to 391). New behaviour is built in Rust only; TypeScript keeps today's behaviour until Rust replaces it. The bare `osq` command, the crate layer gate, the build settings and nextest verify landed as 393 to 396. What is left here is one item from the November setup review that cuts a kernel dependency. The validator gate, the steering planner, autopilot and the server wait.

Items run in parallel. The watcher runs up to `maxConcurrency` approved changes at once when their scopes do not overlap, so an item's `Depends on` line names only what it really needs. Each Rust item works in its own crate where it can. Items in one crate share scope, so the watcher runs them one after another whatever their `Depends on` line says. Since 262 land rebuilds a conflicting `Cargo.lock`, so tasks do not scope it. Land each change as it archives.

osq reads only the `## [slug]` items below. Everything above the first item is for people.

## [rust-scope-files-in-specs] scope_files moves from the loop kernel to the specs kernel

Depends on: nothing

### Goal

The `lint`, `show`, `run` and `archive` features depend on the loop kernel only for `scope_files`. That one import pulls `notify` and the harnesses kernel into each of them, and rebuilds them whenever the loop changes, while the loop is the crate under most work. `scope_files` resolves scope entries with the specs kernel's `scope_covers_path`, so it belongs next to it.

### Context

As of 2026-11-17 (Notion: Rust setup review, November 2026, finding 4):

- `scope_files` lives in `crates/kernel/loop/src/scope.rs` with `scope/files.rs`, under rust-loop's "Scope files" requirement, and is tested by `crates/kernel/loop/tests/scope_files.rs` on `crates/kernel/loop/tests/fixtures/repo/`.
- The loop kernel itself calls it in `active.rs`. The four features' sources import nothing else from the loop kernel; archive's tests still use the loop kernel.
- ADR 027 lists the loop's `scope_files.rs` test as enforcement, rust-core's ADR rows name the loop kernel's scope tests, and rust-archive's spec text names "rust-loop `scope_files`".
- The specs kernel's "Public API" requirement lists every item it exports.

### Requirements

- `scope_files` is exported by the specs kernel with the behaviour and table rust-loop's "Scope files" requirement has today, and that requirement moves to rust-specs.
- The loop kernel and the four features call it there; `lint`, `show` and `run` no longer depend on the loop kernel, and `archive` keeps it only where its tests need it.
- Every spec, ADR and test that names the old place names the new one.

### Non-goals

- Changing what `scope_files` returns.
- Moving `append_line` out of the storage kernel.
