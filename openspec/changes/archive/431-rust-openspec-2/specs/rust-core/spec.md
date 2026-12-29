## ADDED Requirements

### Requirement: OpenSpec parity pin
The OpenSpec version the Rust parity tests compare with SHALL be pinned in the
private workspace package `packages/openspec-parity`, whose only dependency
is the development dependency `@fission-ai/openspec` at the exact version
`2.4.2`. Nothing else SHALL use that package. The root `package.json` keeps
the version TypeScript osq runs, so each of the two reads its own.

#### Scenario: Two pinned versions
- **WHEN** both manifests, `pnpm-workspace.yaml` and `pnpm-lock.yaml` are read
- **THEN** `packages/openspec-parity/package.json` is private with `@fission-ai/openspec` `2.4.2` as its only dependency of any kind, the workspace lists `packages/openspec-parity`, the lock file's importer for it resolves `2.4.2`, and the root manifest's `@fission-ai/openspec` is `1.13.1`

## MODIFIED Requirements

### Requirement: Code ownership
<!-- source: crates/core/**, tests/rust-adrs.test.ts, tests/rust-ci.test.ts, tests/rust-verify-script.test.ts, tests/rust-verify-nextest.test.ts, scripts/verify-rust.sh, scripts/mutants-rust.sh, .cargo/mutants.toml, .github/workflows/rust.yml, rust-toolchain.toml, clippy.toml, tests/rust-clippy-settings.test.ts, tests/rust-workspace-lints.test.ts, tests/rust-workspace-settings.test.ts, packages/openspec-parity/**, tests/openspec-parity-pin.test.ts -->
The rust-core capability SHALL own the `osq-core` crate, the Rust decisions
test, and the Rust workspace's tooling files and their tests.

#### Scenario: Codebase ownership boundaries
- **WHEN** file ownership is resolved for the `Event` enum, the folds or the change typestate
- **THEN** system maps `crates/core/**` to rust-core

#### Scenario: Rust decisions test ownership
- **WHEN** file ownership is resolved for `tests/rust-adrs.test.ts`
- **THEN** system maps it to rust-core

#### Scenario: Rust tooling ownership
- **WHEN** file ownership is resolved for `scripts/verify-rust.sh`, `scripts/mutants-rust.sh`, `.cargo/mutants.toml`, `.github/workflows/rust.yml` and `tests/rust-ci.test.ts`
- **THEN** system maps each to rust-core

#### Scenario: Verify script test ownership
- **WHEN** file ownership is resolved for `tests/rust-verify-script.test.ts`
- **THEN** system maps it to rust-core

#### Scenario: Toolchain file ownership
- **WHEN** file ownership is resolved for `rust-toolchain.toml`
- **THEN** system maps it to rust-core

#### Scenario: Lint settings ownership
- **WHEN** file ownership is resolved for `clippy.toml`, `tests/rust-clippy-settings.test.ts` and `tests/rust-workspace-lints.test.ts`
- **THEN** system maps each to rust-core

#### Scenario: Workspace settings test ownership
- **WHEN** file ownership is resolved for `tests/rust-workspace-settings.test.ts`
- **THEN** system maps it to rust-core

#### Scenario: Nextest check test ownership
- **WHEN** file ownership is resolved for `tests/rust-verify-nextest.test.ts`
- **THEN** system maps it to rust-core

#### Scenario: Parity pin ownership
- **WHEN** file ownership is resolved for `packages/openspec-parity/package.json` and `tests/openspec-parity-pin.test.ts`
- **THEN** system maps each to rust-core

### Requirement: Verify script parity step
`sh scripts/verify-rust.sh` SHALL run the OpenSpec parity step after the
doctests and before the mutation check. The step SHALL run only when
`OSQ_DIFF` names a diff file holding a `diff --git` line whose `a/` or `b/`
path starts with `crates/kernel/specs/`. It SHALL then check that the
pinned OpenSpec, `OSQ_OPENSPEC_BIN` when set and not empty, else
`packages/openspec-parity/node_modules/.bin/openspec`, is an executable file, and SHALL run
`cargo clippy -p osq-kernel-specs --features parity --all-targets --locked -- -D
warnings`, then `cargo test -p osq-kernel-specs --features parity --test
openspec_validate_parity_corpus --test openspec_archive_parity_corpus --locked --
--include-ignored`, as the CI `parity` job does, failing with the first
failing command's exit code.

A missing pinned OpenSpec SHALL fail the script with exit code 1 and the
stderr line `OpenSpec parity needs the pinned OpenSpec at <path>; run pnpm
install`, before either parity command runs. When the step does not run,
the script SHALL print one line and go on: `OpenSpec parity not run: OSQ_DIFF
is not set` when `OSQ_DIFF` is unset or empty, else `OpenSpec parity not run:
the diff touches nothing under crates/kernel/specs/`.

#### Scenario: Parity step by diff
- **WHEN** `sh scripts/verify-rust.sh` runs from the repository root with a recording cargo stub first on `PATH` that answers the pinned version, answers `nextest --version` with `cargo-nextest 0.9.152 (stub)` without recording it and exits 0, and the row's `OSQ_DIFF` and `OSQ_OPENSPEC_BIN`
- **THEN** it exits with the row's code, the cargo calls after `test --workspace --doc --locked` are the row's, and its output holds the row's line:

| `OSQ_DIFF` | `OSQ_OPENSPEC_BIN` | Code | Cargo calls after the doctests | Line |
|---|---|---|---|---|
| unset | an executable stub | 0 | none | `OpenSpec parity not run: OSQ_DIFF is not set` |
| a diff of `crates/core/src/lib.rs` | an executable stub | 0 | the `mutants` call | `OpenSpec parity not run: the diff touches nothing under crates/kernel/specs/` |
| a diff of `crates/kernel/specs/src/lib.rs` | an executable stub | 0 | the parity clippy call, the parity test call, then the `mutants` call | none |
| a diff of `crates/kernel/specs/src/lib.rs` | a path that does not exist | 1 | none | `OpenSpec parity needs the pinned OpenSpec at <that path>; run pnpm install` |

#### Scenario: Parity failure fails the script
- **WHEN** the script runs with a diff of `crates/kernel/specs/src/lib.rs`, an executable stub `OSQ_OPENSPEC_BIN`, and a cargo stub that exits 3 for any call holding `--features parity`
- **THEN** it exits 3 and makes no `mutants` call
