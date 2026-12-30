---
title: osq server start and stop run the Rust server
depends_on: ["452"]
verify: sh scripts/verify-rust.sh
features:
  reads: []
---
## Goal

`osq server start` runs the Rust server in the background, for a phone and for
`osq` on other machines. It survives a new build, a crash and a closed terminal,
and never ends while a command runs. A land there reaches `origin` first.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines.

The code was tried on 2026-12-30 on a copy of this repository, on top of the
code of `rust-server-forward`. Every workspace test passed but the link gate,
which needs this plan's deltas, and of 133 mutants on the changed lines none was
missed in the end. A copy of the built binary ran `osq server start` in a
scratch project, answered for it, went on with a new build by itself and ended
with `osq server stop`.

## Non-goals

- Removing the TypeScript server, or moving a clone that runs it.
- Sign-in, or listening on another address than loopback.
- More than one project on a server.
- `osq status` naming the server.
- Another land mode than a push.

## Surface

- Added: `osq server start` and `osq server stop`, and the table `[serve.server]` with `port`, `name` and `project`.
- Added, in no help: `serve --server`, `server --supervisor` and `land <id> --publish`, which osq gives itself.
- Until now `osq server` was only in `osq-ts`. Both use the same record, so they refuse each other in one project.

## Decisions

- ADR 022: the server crate and the watch feature do not know each other. They share the record in storage and the settings in config.
- ADR 023: unchanged. `tokio` gets its feature `time`, which the workspace already builds.
- ADR 024: every new test carries its `Covers:` line.
- ADR 025: `server.json` and `server.log` are in the watch state folder, with TypeScript's names and keys.
- ADR 026: unchanged.
- ADR 027: unchanged.
- ADR 028: `server` belongs to the watch feature, which already has the supervisor.
- ADR 029: the new table is read by hand like the others, and an unknown key fails.
- ADR 030: unchanged. Commands on the server still run through `run_command`.
- ADR 031: unchanged.
- ADR 032: the supervisor is the watch service's, with its delays. A server ends itself, so a stop never cuts off a command.
- ADR 033: unchanged.
- ADR 034: this is the only place that turns on the endpoints of section 9 for other machines.
- ADR 035: unchanged.

## Assumptions

- A server that has to end holds the turn of the running command, so a command that waits then gets no answer, and the person runs it again.
- `land <id> --publish` typed by a person works and is not advertised. It pushes only a fast-forward.
- A second start within the moment before the first supervisor wrote its record ends as for `osq watch`: the later record wins, and the other supervisor ends.

## Contract

The deltas below hold the contract.

## Human steps

None

## Delta

- `specs/rust-config/spec.md`: adds "Server settings"; "Serve settings" names the table.
- `specs/rust-storage/spec.md`: adds "Server record".
- `specs/rust-vcs/spec.md`: adds "Remote branches"; "Git command" gives their limit.
- `specs/rust-land/spec.md`: adds "Land publishes"; "Land arguments" takes `--publish`.
- `specs/rust-server/spec.md`: adds "Server document", "Server lands publish", "Server ends between commands" and "Server mode"; "Serve command" takes `--server`.
- `specs/rust-watch/spec.md`: adds the six requirements of `osq server`; "Watch command" and "Restart rule" name the server.
- `specs/rust-cli/spec.md`: adds "A server from start to stop"; "Command access" lists `server`.
