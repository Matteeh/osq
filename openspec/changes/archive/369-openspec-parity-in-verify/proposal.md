---
title: Rust verify runs the OpenSpec parity tests when a change touches the specs kernel
depends_on: []
verify: node -e "const c=require('child_process');for(const a of [['pnpm',['verify']],['sh',['scripts/verify-rust.sh']]]){const r=c.spawnSync(a[0],a[1],{stdio:'inherit'});if(r.status!==0)process.exit(1)}"
features:
  reads: [rust-specs]
---
## Goal

A specs-kernel change that breaks parity with OpenSpec passes osq's verify
today and fails only in GitHub CI after a push. `sh scripts/verify-rust.sh`
now runs the parity clippy and tests, as the CI `parity` job does, exactly
when `OSQ_DIFF` names a file under `crates/kernel/specs/`, and fails when the
pinned OpenSpec is missing instead of passing without the check.

## Verify

The verify runs `pnpm verify`, whose tests drive the script with a recording
cargo stub, a fake diff and a fake OpenSpec, then `sh scripts/verify-rust.sh`
itself on this change, whose diff touches no specs-kernel file.

## Non-goals

- The weekly run against the latest OpenSpec; CI keeps it.
- Running parity on every Rust change.
- Changing the CI workflow; its `rust` job runs the script without `OSQ_DIFF`, so it prints the not-run line.

## Surface

- Changed: `sh scripts/verify-rust.sh` prints `OpenSpec parity not run: OSQ_DIFF is not set` or `OpenSpec parity not run: the diff touches nothing under crates/kernel/specs/`, or runs the parity step.
- Added: the failure line `OpenSpec parity needs the pinned OpenSpec at <path>; run pnpm install`.

## Decisions

- ADR 024: the parity step sits next to the mutation check that already reads `OSQ_DIFF`, so verify and CI keep running one script.
- ADR 026: the Node OpenSpec CLI still runs only as a dev and CI parity check, never at runtime; this adds the dev check for the changes that can break parity.
- ADR 006: a missing OpenSpec fails the gate instead of passing it without the check.
- ADR 022: no crate changes; the script runs the specs kernel's own parity tests.
- ADR 023: the script stays a short sequence of named steps with a comment each.
- ADR 025: no file formats change.
- ADR 027: no scheduling changes.
- ADR 028: no feature changes.
- ADR 029: no config changes; `OSQ_OPENSPEC_BIN` is the parity tests' existing override.
- ADR 030: no feature events change.
- ADR 031: no loop changes.
- ADR 032: no runtime changes.
- ADR 007: verify runs with its role environment; the parity tests find the binary through `OSQ_OPENSPEC_BIN` or `node_modules`, as they do in CI.

## Assumptions

- Change worktrees hold `node_modules/.bin/openspec`, because `vcs.prepare` runs `pnpm install --frozen-lockfile` there; the 356 worktree does.
- The parity corpus tests take a few minutes, which only specs-kernel changes pay.

## Contract

The delta below holds the contract: rust-core "Verify script parity step".

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-core/spec.md`: ADDED "Verify script parity step".
