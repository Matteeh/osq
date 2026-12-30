---
title: Approve, land, reject and retry work from the Rust server
depends_on: ["444", "446"]
verify: sh scripts/verify-rust.sh
features:
  reads: []
---
## Goal

A person decides from a browser or a phone. The page of a change shows what can
be done with it now, and a tap runs the same command as the command line, on a
server that only that page can write through.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines.

The code was tried on 2026-12-30 on a copy of this repository, on top of 446.
Every Rust test passed, clippy found nothing, and a tap sent to the built
`osq serve` rejected a change. The mutation check ran 136 mutants and missed
three. "What a tap gives", "Bodies of a tap" and "A write without proof" each
have a case for one of them now, and they are caught.

## Non-goals

- Commands forwarded from an `osq` on another machine, `/api/commands` and `/api/files/`. TypeScript serves them only on an osq server, never from `osq serve`, so they are `rust-server-forward` in the queue.
- Sign-in, or listening on any address other than loopback.
- Showing a command's output while it runs.
- A tap for `sync` or any other command.

## Surface

- Added: GET and POST `/api/actions/<change>` on `osq serve`, which answered only reads until now.
- Added: the crate `getrandom` as a direct dependency. It is in `Cargo.lock` already.

## Decisions

- ADR 022: the show feature decides what a change offers, and the server maps a tap to a command and nothing more.
- ADR 023: unchanged.
- ADR 024: every new test carries its `Covers:` line.
- ADR 025: nothing new is written to disk. The token lives in memory.
- ADR 026: unchanged.
- ADR 027: unchanged.
- ADR 028: a tap runs a feature's `run`, as the command line does.
- ADR 029: no new key. `serve.allowedHosts` also decides the origins.
- ADR 030: features react to a tap's events as to the command line's, because both use `run_command`.
- ADR 031: two writers on one change are kept apart by the change's lock. The one tap at a time is for the page.
- ADR 032: unchanged.
- ADR 033: unchanged.
- ADR 034: section 9 as written, except forwarded commands. Its table of rules without a test loses one row, and another names `rust-server-forward`.
- ADR 035: unchanged.

## Assumptions

- Until sign-in exists, whoever reaches the port with an allowed host can approve and land. On this machine that is any program of the same user, which can already run `osq`. Behind a proxy it is everyone the proxy lets in.
- The server does not check a tap against the list of actions. The command refuses what the change does not allow, as in TypeScript.
- `opened`, the notices a person opened before approving, is checked and then dropped. Rust `osq approve` has no place to record it yet.
- `error.next` is always null. Rust commands name the next step in the error's text.
- The page offers `plan` only when Rust `osq plan --run` would accept it: git on, a `[planner]` with `pi`, an unapproved change with a prompt. This repository names no `[planner]`, so it gets no Plan button.
- Two more differences from TypeScript: a change that starts with `-` is refused, and a foreign host gets `request refused` on a write too.
- Stopping `osq serve` ends a tap that still runs, as Ctrl-C ends the same command in a shell.

## Contract

The deltas below hold the contract.

## Human steps

None

## Delta

- `specs/rust-show/spec.md`: adds "Actions operation", "Offered actions" and "Planner offer"; "Graph operation" is no longer the last one.
- `specs/rust-server/spec.md`: adds "Taps", "Write token", "Taps over HTTP", "Write proof" and "Tap bodies"; "HTTP server", "Request guard" and "Operation routes" make room for them.
- `specs/rust-approve/spec.md`, `specs/rust-land/spec.md`, `specs/rust-retry/spec.md`: the four commands get the access `Human`.
- `specs/rust-cli/spec.md`: "Served operations" lists `actions` and proves a tap with the built binary.
- `specs/rust-core/spec.md`: "Rust rebuild decisions" lists ADR 034's two new checks.
