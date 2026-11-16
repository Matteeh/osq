---
title: The Rust workspace builds with line-table debug info, a locked lock file and no unused settings
depends_on: []
verify: node -e "const c=require('child_process');for(const a of [['pnpm',['verify']],['sh',['scripts/verify-rust.sh']]]){const r=c.spawnSync(a[0],a[1],{stdio:'inherit'});if(r.status!==0)process.exit(1)}"
features:
  reads: [rust-run, rust-config, rust-runners, rust-loop, rust-report, cli-foundation, spec-lint-and-approve]
---
## Goal

The `target` folder is 49 GB because 425 test binaries each carry full debug
info, verify rewrites a stale `Cargo.lock` instead of failing, and the
manifest claims a Rust version nothing builds on. Small settings fix each:
line-table debug info, `--locked` on every cargo call that builds or tests,
`rust-version` equal to the pinned toolchain, and no unused entries.

## Verify

The command runs `pnpm verify`, then `sh scripts/verify-rust.sh`. The first
proves the settings tests and the verify script's and CI's command lines
against a recording cargo; the second runs the format check, clippy under
the new `rust-version`, every Rust test with the stale-lock corpus test, and
the mutation check on the lines this change touches.

## Non-goals

- cargo-nextest; `rust-nextest-verify` adds it.
- Cleaning the existing `target` folder; a human runs `cargo clean` once.
- `--locked` for `scripts/mutants-rust.sh`; cargo-mutants builds a copy of the tree, so it cannot rewrite the repository's lock.
- A newer Rust toolchain; the pin stays 1.99.1.
- Any behaviour change in the eight files clippy flags; each `Duration` keeps its length.

## Surface

None

## Decisions

- ADR 022: no crate boundary changes; the stale-lock test lives in core's tests because rust-core owns the verify script.
- ADR 023: `rust-version` now equals the pinned toolchain, so clippy applies its newest lints; the sixteen `Duration` calls it then flags are rewritten, and no lint is loosened.
- ADR 024: the new tests name their scenarios; the stale-lock test is a corpus test, and the recording-cargo tests are its fast counterpart.
- ADR 025: no file formats change.
- ADR 026: the parity commands gain `--locked` in the script and in CI alike, so the two stay equal.
- ADR 027: no scheduling changes.
- ADR 028: no feature changes.
- ADR 029: no config changes.
- ADR 030: no feature events change.
- ADR 031: no loop changes.
- ADR 032: no runtime changes.

## Assumptions

- With `rust-version = "1.99.1"`, clippy flags exactly sixteen `Duration::from_secs` calls in eight files and nothing else. Measured on 2026-11-16 in a scratch copy of main with `cargo clippy --workspace --all-targets --locked --keep-going`; a change that lands first and adds a whole-minute `from_secs` would add one more.
- Removing the unused `insta` entry leaves `Cargo.lock` as it is; the scratch copy built with `--locked` after the removal.
- `osq-kernel-agents` is a workspace dependency no member names yet. It stays, since it is a member crate, and the unused rule covers only entries without a `path`.
- A captured backtrace names file and line under `line-tables-only` and not with debug info off; both were tried in the scratch copy.
- `cargo fmt` takes no `--locked`, and no environment variable stands in for the flag, so each build or test call carries it.

## Contract

The rust-core delta holds the contract: "Workspace build settings" and
"Locked builds" are new, and the requirements that quote the script's and
CI's cargo commands repeat them with `--locked`.

## Human steps

### Before approval

None

### After landing

- Run `cargo clean` once in each checkout that builds Rust, here and in the server clone, to drop the old full-debug binaries; the next build is smaller.

## Delta

- `specs/rust-core/spec.md`: ADDED "Workspace build settings" and "Locked builds"; MODIFIED "Code ownership", "Verify script mutation step", "Corpus tests", "Rust CI parity job", "Verify script toolchain check", "Verify script parity step" and "Verify script rustdoc check".

Tasks 1 and 2 share the root `Cargo.toml` and `tests/rust-workspace-settings.test.ts`: task 1 owns both, and task 2, which runs after it, extends both.
