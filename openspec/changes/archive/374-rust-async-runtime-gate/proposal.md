---
title: No Rust crate below the server depends on an async runtime
depends_on: []
verify: node -e "const c=require('child_process');for(const a of [['pnpm',['verify']],['sh',['scripts/verify-rust.sh']]]){const r=c.spawnSync(a[0],a[1],{stdio:'inherit'});if(r.status!==0)process.exit(1)}"
features:
  reads: [rust-loop, cli-foundation, spec-lint-and-approve]
---
## Goal

ADR 032 keeps core, every kernel, every feature and the loop synchronous,
with async only at the server's edge. Nothing checks it, so one dependency
added for convenience would bring a runtime into every crate and test. A
linter kernel scan of `Cargo.lock` names every core, kernel or feature
crate that reaches `tokio`, `async-std` or `smol`, and a corpus test that
`sh scripts/verify-rust.sh` runs fails on any. ADR 032 names the test in its
`checks`.

## Verify

The verify runs `pnpm verify`, whose `tests/rust-adrs.test.ts` checks ADR
032's checks and that each check file exists, then `sh
scripts/verify-rust.sh`, which runs the linter's fixture tests and the
corpus test over this repository's `Cargo.lock`.

## Non-goals

- Banning `async fn` in source; the dependency gate is enough while no runtime is reachable.
- The server app, which may depend on a runtime.
- The other unenforced lines of ADR 032; each is its own queue item.

## Surface

None

## Decisions

- ADR 032: this is the first line of its Enforcement list; the corpus test joins its `checks`.
- ADR 022: the scan lives in the linter kernel, which reads files and calls no feature.
- ADR 023: reading the lock, classifying members and walking the graph are small pure functions under one reader.
- ADR 024: each public item carries `Implements:` tags, and each test names its scenario; the corpus test follows rust-core "Corpus tests".
- ADR 025: no file formats change.
- ADR 026: no OpenSpec changes.
- ADR 027: no scheduling changes.
- ADR 028: no feature changes.
- ADR 029: no config changes; the runtime list is a constant, since it is a rule, not a setting.
- ADR 030: no feature events change.
- ADR 031: no loop changes.

## Assumptions

- `Cargo.lock`'s `dependencies` entries name a package as `<name>` or `<name> <version>`, and the scan matches on the name only, as the brief asks.
- Fixture workspaces with their own `Cargo.toml` already sit under `crates/kernel/linter/tests/fixtures/`, so cargo leaves them alone.

## Contract

The deltas below hold the contract: rust-linter ADDED "Async runtime gate",
and rust-core MODIFIED "Rust rebuild decisions", where only ADR 032's
sentence and its row's checks change.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-linter/spec.md`: ADDED "Async runtime gate".
- `specs/rust-core/spec.md`: MODIFIED "Rust rebuild decisions".

No two tasks share a file.
