---
title: The dashboard updates itself from the Rust server
depends_on: ["420"]
verify: sh scripts/verify-rust.sh
features:
  reads: []
---
## Goal

An open dashboard shows a change moments after it happens, without a reload.
The Rust server gets `/api/events`, which tells each browser which changes to
read again. The dashboard already listens to that path on the TypeScript
server, so it needs no change. A phone that lost its connection reads
everything again when it is back, which the TypeScript server does not do.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines.

The code was tried on a throwaway copy of this repository on 2026-12-30. Every
scenario below passed, and so did the tests of the config, init and server
crates, and clippy on those and the CLI. Run on this repository, a touched plan
file gave one event with its id, and a minute in which tasks ran but only the
loop's own bookkeeping changed gave none. The rest of the workspace's tests,
the corpus tests and the mutation check were not run, because the watcher was
running tasks.

## Non-goals

- Sending state in an event.
- WebSockets.
- An event for a running task's live output. The loop's bookkeeping gives no news today, and that stays.
- Messages that keep an idle connection alive. A dead connection is noticed at the next event.
- The other pages of the dashboard, which are `rust-server-pages`.
- The TypeScript server.

## Surface

- Added: `/api/events` and `/p/<project>/api/events` of `osq serve`.
- Added: `serve.eventDebounceMs` (config key), 100 by default, in `osq.toml` and in the template `osq init` writes.
- Changed: `osq serve` fails with `cannot watch <path>: <error>` when it cannot watch the project's files.

## Decisions

- ADR 022: the server uses the loop kernel's watcher, and only `http/` knows the stream.
- ADR 023: unchanged.
- ADR 024: every new test carries its `Covers:` line.
- ADR 025: the new key lives in `[serve]`.
- ADR 026: unchanged.
- ADR 027: unchanged.
- ADR 028: unchanged.
- ADR 029: the gathering time comes from config, and the poll is `watch.pollSeconds`.
- ADR 030: unchanged; a browser event is not a feature event.
- ADR 031: unchanged.
- ADR 032: the file watch runs on a plain thread, and async stays in the server. Only the loop kernel uses `notify`.
- ADR 033: unchanged.
- ADR 034: section 8 as written: one watcher per project, ids only, an empty list for anything, and a full read after a reconnect.
- ADR 035: unchanged.

## Assumptions

- `futures-util` becomes a direct dependency of the server, for the stream `axum` asks for. It is already in `Cargo.lock` through `axum`, so nothing new is downloaded.
- A project whose files cannot be watched should not be served, since its dashboard would silently show old facts.

## Contract

The deltas below hold the contract.

## Human steps

None

## Delta

- `specs/rust-config/spec.md`: the key `serve.eventDebounceMs`.
- `specs/rust-init/spec.md`: the key in the config template.
- `specs/rust-server/spec.md`: adds "Change events" and "Project watch"; "HTTP server", "Operation routes", "JSON answers" and "Serve command" name them.

Tasks 2 and 3 share `crates/apps/server/src/lib.rs`: task 2 exports `Announcer`, task 3 adds a module.
