---
title: osq can say which parts of the software use each other
depends_on: ["474"]
verify: sh scripts/verify-rust.sh
features:
  reads: [rust-server, rust-specs]
---
## Goal

Before a person changes a part, they want to know what could break. The code
already says which part uses which, but osq gives it to nobody.

One new read operation, `/api/links`, lists the parts and the parts each one
uses. It comes from `Cargo.lock` and from who owns which crate, so nobody
writes it down and it cannot go out of date. The dashboard shows it next.

## Verify

`sh scripts/verify-rust.sh`

It runs the format check, clippy, every Rust test and the mutation check on the
changed lines.

## Non-goals

- Uses between parts written in TypeScript or another language. They are left out, not guessed.
- Uses between files or functions inside one part.
- The dashboard's page of a part, which is its own change.

## Surface

- Added: `/api/links` (read operation)

## Decisions

- ADR 017: uses are read for Rust only, and a part in another language is not listed.
- ADR 022: the linter kernel reads the workspace, and the docs feature joins it with the owners.
- ADR 023: unchanged.
- ADR 024: the new tests carry their `Covers:` lines.
- ADR 025: nothing is written.
- ADR 026: ownership comes from the living specs.
- ADR 027: unchanged.
- ADR 028: the operation is offered by the docs feature, so no server code changes.
- ADR 029: unchanged.
- ADR 030: unchanged.
- ADR 031: unchanged.
- ADR 032: unchanged.
- ADR 033: unchanged.
- ADR 034: `/api/links` is new and the existing documents keep their form.
- ADR 035: unchanged; no state is read.

## Assumptions

- A crate that only tests use counts as used, because `Cargo.lock` does not tell them apart.
- A workspace with a wildcard in its members is refused, as the linter's other scans do.

## Contract

The exact text is in `specs/`.

## Human steps

None

## Delta

- `specs/rust-linter/spec.md`: which members a member uses.
- `specs/rust-docs/spec.md`: the `links` operation.
- `specs/rust-cli/spec.md`: `links` in the list of served operations.
