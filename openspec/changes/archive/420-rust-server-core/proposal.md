---
title: osq serve starts a Rust server with one door between HTTP and the features
depends_on: ["419", "421"]
verify: sh scripts/verify-rust.sh
check: pnpm verify
creates:
  - name: rust-server
    group: rust
features:
  reads: [rust-loop, rust-inbox, cli-foundation, spec-lint-and-approve]
---
## Goal

`osq serve` starts a server in Rust and answers its first request, the inbox.
It has the shape ADR 034 decides, so every later server item adds to it without
changing it:

- `http/` turns a request into a call and its answer into bytes, and knows no
  osq logic;
- `dispatch/` is the one door: it finds the project, checks who may ask, and
  calls the loop kernel. It knows nothing of HTTP, so MCP can use it as it is;
- the features come from the CLI's own list. A feature that offers an operation
  gets its address without a change to the server.

Two gates keep it that way: one on which crates may depend on which, and one on
what each folder of the server may name.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines. `pnpm verify` runs
once as the change's `check`, because the last task edits a TypeScript test.

Tasks 1 to 5 were built in a throwaway clone on 2026-12-28, on top of 419 and
421. Their tests passed, clippy was clean, and `osq-rs serve` gave the same inbox as
`osq-rs --json`.
The mutation check found nothing either, but its parallel jobs shared one build folder,
which was found on 2026-12-29 to hide missed mutants. A task may therefore still meet
one; a new case in its own test file is then the way out, as AGENTS.md says.

## Non-goals

- Writes, live updates, MCP, the dashboard's files and the other documents. Each has its own queue item.
- `osq server start`, the service on its own clone, and forwarded commands.
- `--open` and `--export`. Both need the dashboard: `rust-server-ui`.
- Moving `rusqlite` out of the report feature. That is change 422, `rust-query-in-storage`, as the brief allows.
- Sign-in. Like TypeScript's server, this one trusts who reaches it, and only loopback does.

## Surface

- Added: `osq-rs serve` (command)
- Added: `osq-rs serve --port <port>` (flag)
- Added: `[serve]` with `port`, `allowedHosts` and `maxCalls` in `osq.toml` (config keys)

## Decisions

- ADR 022: the server is an app crate. The CLI may depend on it, and it depends on no feature.
- ADR 023: small files per concern, workspace lints inherited, both new dependencies pinned once in the workspace manifest.
- ADR 024: each public item names its `Implements:`, and each new test its `Covers:`.
- ADR 025: no stored format changes.
- ADR 026: no OpenSpec work.
- ADR 027: unchanged. Nothing is scheduled differently.
- ADR 028: `serve` is a feature like any other, built with the registry as `watch` is.
- ADR 029: `[serve]` is read by hand with strict keys, and keeps TypeScript's names and defaults.
- ADR 030: dispatch calls `run_operation`, which delivers events after a write. This change serves only reads.
- ADR 031: unchanged. Reads take no lock.
- ADR 032: tokio stays in the server crate, and only `HttpServer::start` builds a runtime, so other commands start none.
- ADR 033: unchanged.
- ADR 034: this builds sections 1, 3, 5 and 12 and the host guard of section 9. Its gates join the ADR's `checks`.
- ADR 035: the server reaches state only through features.

## Assumptions

- The port stays 4173, TypeScript's. While both servers exist, only one of them can use it at a time; `--port` picks another.
- A request with a name the server does not know gets 403, also for a read. TypeScript checks the host only on writes. Someone who opens the dashboard through a Tailscale name must have it in `serve.allowedHosts`.
- A path under `/p/` is mounted for each known project and is not a pattern, so an unknown project is a plain 404.
- A stop does not wait for a call that still runs. Every call is a read so far; `rust-server-actions` decides what a write needs.
- `axum` and `tokio` add 27 packages to `Cargo.lock`. ADR 034 accepted them.

## Contract

The deltas below hold the contract.

## Human steps

None

## Delta

- `specs/rust-server/spec.md`: a new capability with Code ownership, Access check, Dispatch, Projects, HTTP server, Request guard, Operation routes, JSON answers and Serve command.
- `specs/rust-config/spec.md`: ADDED Serve settings; MODIFIED Config file, which lists the new table.
- `specs/rust-init/spec.md`: ADDED Init server settings.
- `specs/rust-linter/spec.md`: ADDED Server in the crate layers, Server layer names and Workspace server layers; MODIFIED Crate layer gate, which names the exception.
- `specs/rust-cli/spec.md`: ADDED Served operations; MODIFIED Feature registry and CLI reference table.
- `specs/rust-core/spec.md`: MODIFIED Rust rebuild decisions, on top of 419's text.

Tasks 2 and 3 share `crates/apps/server/src/lib.rs`: task 2 creates it, and task
3 adds its two modules.
