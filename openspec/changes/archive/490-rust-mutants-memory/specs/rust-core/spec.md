# Spec Delta: rust-core

## MODIFIED Requirements

### Requirement: Code ownership
<!-- source: crates/core/**, tests/rust-adrs.test.ts, tests/rust-ci.test.ts, tests/rust-verify-script.test.ts, tests/rust-verify-nextest.test.ts, tests/rust-mutants-memory.test.ts, scripts/verify-rust.sh, scripts/mutants-rust.sh, .cargo/mutants.toml, .github/workflows/rust.yml, rust-toolchain.toml, clippy.toml, tests/rust-clippy-settings.test.ts, tests/rust-workspace-lints.test.ts, tests/rust-workspace-settings.test.ts, packages/openspec-parity/**, tests/openspec-parity-pin.test.ts -->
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

### Requirement: Mutation script
`scripts/mutants-rust.sh` SHALL run cargo-mutants over the Rust workspace,
or over only the lines of the diff file its one argument names, keep the
output in a temporary folder outside the source tree, exit 0 when the diff
touches no Rust line, and exit non-zero when a mutant is missed or times out
or the unmutated tests fail. `.cargo/mutants.toml` SHALL hold an
`exclude_re` entry only for a mutant shown to be equivalent, with a comment
saying why. It SHALL set `test_tool = "nextest"`, so cargo-mutants runs each
mutant's tests with cargo-nextest, whether the script or a person starts it.

The script SHALL run cargo-mutants under `ulimit -v`, so no process the check
starts gets more than `OSQ_MUTANTS_MEMORY_KB` kilobytes of address space,
10000000 when it is not set. A system that refuses the limit SHALL run the check
without it, and print nothing about that.

#### Scenario: rust-core has no missed mutants
- **WHEN** `sh scripts/mutants-rust.sh` runs with no argument on the repository
- **THEN** it exits 0, and the repository holds no `mutants.out` folder afterwards

#### Scenario: Mutation settings exclude nothing
- **WHEN** `.cargo/mutants.toml` is read
- **THEN** it holds no `exclude_re` entry with a pattern in it

#### Scenario: Mutation settings use nextest
- **WHEN** `.cargo/mutants.toml` is read
- **THEN** it holds the line `test_tool = "nextest"`

#### Scenario: Mutation check memory limit
- **WHEN** a test runs `sh scripts/mutants-rust.sh` with a `cargo` on PATH that prints `ulimit -v` and exits 2, as each row says
- **THEN** the script exits 2, prints the row's limit and writes nothing to standard error:

| Run | Limit |
|---|---|
| `OSQ_MUTANTS_MEMORY_KB` not set | `10000000` |
| `OSQ_MUTANTS_MEMORY_KB` is `8000000` | `8000000` |
| not set, in a shell that already ran `ulimit -v 5000000` | `5000000` |
