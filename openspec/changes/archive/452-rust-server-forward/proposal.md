---
title: An osq on another machine runs its commands on the Rust server
depends_on: ["451"]
verify: sh scripts/verify-rust.sh
creates:
  - name: rust-remote
    group: rust
features:
  reads: []
---
## Goal

With `OSQ_SERVER` set, `osq` on a laptop works on the project of the server:
every command prints what it would print there, and a planner on the laptop
edits local files.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines.

The code was tried on 2026-12-30 on a copy of this repository, on top of the
code of 448 and the dashboard. All 1,976 workspace tests passed but the link
gate, which needs this plan's deltas. Of 170 mutants on the changed lines one
was missed, the check of a change's folder name after a plan; the two rows `..`
and `007-a/x` of "Plans without a copy" close it. With the real binary, `osq
inbox`, `plan`, an edit and `lint` worked from another folder against a server,
and a call to a public HTTPS address got that address's answer.

## Non-goals

- The TypeScript client. The human decided on 2026-12-30 that only Rust `osq` talks to the Rust server.
- Starting a server that accepts commands. `osq serve` never does, and `rust-server-start` adds the one that does.
- Sign-in, or listening on another address than loopback.
- Output line by line while a command runs, and a brief sent from the laptop.
- `osq mcp` on a server.

## Surface

- Changed: with `OSQ_SERVER` set, Rust `osq` runs its commands on that server. Until now it ignored the variable, except that `osq mcp` refused to start.
- Added: the crate `osq-kernel-remote`, and the dependency `ureq` with `rustls` for HTTPS, which brings about 15 crates.

## Decisions

- ADR 022: the client is a kernel crate, because only the kernel reaches the network. The command line only chooses between here and there.
- ADR 023: unchanged. `ureq` gets its version in the workspace.
- ADR 024: every new test carries its `Covers:` line.
- ADR 025: a new folder below `~/.osq/remote`, as in TypeScript.
- ADR 026: unchanged.
- ADR 027: unchanged.
- ADR 028: a `Command` gains the arguments that keep it local.
- ADR 029: no new key.
- ADR 030: a forwarded command runs through `run_command`, so its events are delivered.
- ADR 031: unchanged. The change's own lock still guards it from the watcher.
- ADR 032: `ureq` is blocking, so the client starts no async runtime.
- ADR 033: unchanged.
- ADR 034: section 9 changes with the human's decision. A request is the name and the arguments as typed, and the answer is one JSON document when the command ends, like a tap's, where the ADR had TypeScript's request and lines. Its rules about writes get their tests.
- ADR 035: unchanged.

## Assumptions

- `sync` is `Human`, because it writes a merge. `queue approve` and `plan --brief` stay local, as in TypeScript.
- Commands and taps share one turn. A tap that finds it taken gets 409 as today, and a command waits, because a person at a terminal would only type it again.
- A connection without a time limit is what ADR 034 already accepts for a tap.

## Contract

The deltas below hold the contract.

## Human steps

None

## Delta

- `specs/rust-remote/spec.md`: the new capability.
- `specs/rust-core/spec.md`: adds "Local arguments" and "Printed"; "Rust rebuild decisions" lists ADR 034's new checks.
- `specs/rust-loop/spec.md`: adds "Printed run".
- `specs/rust-storage/spec.md`: adds "Plan file sets".
- `specs/rust-plan/spec.md`: adds "Plan file set operations"; "Plan file operations" names them.
- `specs/rust-server/spec.md`: adds "Forwarded commands", "Commands from another machine" and "Plan files from another machine"; "Request guard", "Write token", "Write proof" and "Taps over HTTP" name them.
- `specs/rust-cli/spec.md`: adds "Command access" and "Remote command line"; "Served operations" lists the two operations, and "CLI entry point" reads `OSQ_SERVER`.
