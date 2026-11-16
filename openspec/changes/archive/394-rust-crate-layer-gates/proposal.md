---
title: The Rust linter fails a crate that depends across its layer or does not inherit the workspace lints
depends_on: []
verify: node -e "const c=require('child_process');for(const a of [['pnpm',['verify']],['sh',['scripts/verify-rust.sh']]]){const r=c.spawnSync(a[0],a[1],{stdio:'inherit'});if(r.status!==0)process.exit(1)}"
features:
  reads: [cli-foundation, spec-lint-and-approve]
---
## Goal

Two rules the Rust ADRs promise a gate for hold only by habit. Cargo accepts
a feature that depends on a feature, and a crate without `[lints] workspace
= true` escapes every lint silently. With the loop landing changes by
itself, both get a gate: the linter kernel names every such crate, and a
corpus test fails verify when this workspace has one.

## Verify

The command runs `pnpm verify`, then `sh scripts/verify-rust.sh`. The first
proves the ADR test with the two ADRs' new checks; the second runs the
format check, clippy, every Rust test with the new corpus test, and the
mutation check on the lines this change touches.

## Non-goals

- The one-public-item rule for feature crates.
- cargo-deny.
- A local `[lints]` entry that weakens a workspace lint, and `#[allow(...)]` without a reason; both stay open in ADR 023.
- Removing `crates/kernel/loop/tests/loop_dependencies.rs`; it stays as the loop's own check.
- A lint finding in `osq lint`; the gate runs as a test in verify, like the async runtime gate.

## Surface

None

## Decisions

- ADR 022: this is its layer gate; the scan lives in the linter kernel, which reads files and calls no feature, and the corpus test joins its `checks`.
- ADR 023: this is the inherited-lints half of its lint gate, and the corpus test joins its `checks`; reading the lock, ranking layers and reading a manifest are small pure functions under one reader.
- ADR 024: each public item carries `Implements:` tags, and each test names its scenario; the corpus test follows rust-core "Corpus tests".
- ADR 025: no file formats change.
- ADR 026: no OpenSpec changes.
- ADR 027: no scheduling changes.
- ADR 028: no feature changes.
- ADR 029: no config changes; the layer folders are constants, since they are a rule, not a setting.
- ADR 030: no feature events change.
- ADR 031: no loop changes.
- ADR 032: no runtime changes.

## Assumptions

- Dependencies are read from `Cargo.lock`, as the async runtime gate reads them, not from each manifest's dependency tables as the brief says. The lock names every direct dependency whatever table or form declares it, so dev and build dependencies count too; only the lints rule reads the member's manifest.
- An app depending on an app is a finding, as the brief's "same or a higher layer" says; today there is one app.
- A member outside the four layer folders is a finding, so a new folder cannot sidestep the gate.
- Today's workspace has no finding: checked by hand on 2026-11-16 over all 27 members.

## Contract

The deltas below hold the contract: the gate in rust-linter, and the two
ADRs' checks in rust-core.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-linter/spec.md`: ADDED "Crate layer gate".
- `specs/rust-core/spec.md`: MODIFIED "Rust rebuild decisions".

No two tasks share a file.
