# Spec Delta: rust-core

## MODIFIED Requirements

### Requirement: Code ownership
<!-- source: crates/core/**, tests/rust-adrs.test.ts, tests/rust-ci.test.ts, tests/rust-verify-script.test.ts, tests/rust-verify-nextest.test.ts, tests/rust-mutants-memory.test.ts, scripts/verify-rust.sh, scripts/mutants-rust.sh, scripts/archive-corpus.sh, tests/archive-corpus.test.ts, .cargo/mutants.toml, .github/workflows/rust.yml, rust-toolchain.toml, clippy.toml, tests/rust-clippy-settings.test.ts, tests/rust-workspace-lints.test.ts, tests/rust-workspace-settings.test.ts, packages/openspec-parity/**, tests/openspec-parity-pin.test.ts -->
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

### Requirement: Rust CI mutation check
Rust CI SHALL install cargo-mutants 27.1.0 and run `scripts/mutants-rust.sh`
on the diff of each push and pull request to main, and with no argument on a
weekly schedule, so a missed mutant fails the job. Its `cargo` and `mutants`
jobs SHALL install cargo-nextest 0.9.152 before the step that runs the
tests, since the verify script and cargo-mutants both run them with it.

#### Scenario: Rust CI runs the mutation check
- **WHEN** `.github/workflows/rust.yml` is read
- **THEN** it holds each fact below:

| Part | Fact |
|---|---|
| `on` | `push` and `pull_request` on branch `main`, and one `schedule` entry with a `cron` |
| `jobs.cargo` | checks out with `fetch-depth: 0` |
| `jobs.cargo` | runs `sh scripts/verify-rust.sh` |
| `jobs.mutants` | checks out with `fetch-depth: 0` |
| `jobs.mutants` | runs `cargo install cargo-mutants --version 27.1.0 --locked` |
| `jobs.mutants` | outside the schedule, writes the diff from the push's or pull request's base to `HEAD` to a file and runs `sh scripts/mutants-rust.sh` with that file |
| `jobs.mutants` | on the schedule, runs `sh scripts/mutants-rust.sh` with no argument |

#### Scenario: Rust CI installs cargo-nextest
- **WHEN** `.github/workflows/rust.yml` is read
- **THEN** it holds each fact below:

| Part | Fact |
|---|---|
| `jobs.cargo` | runs `cargo install cargo-nextest --version 0.9.152 --locked` in a step after the cache step and before the step that runs `sh scripts/verify-rust.sh` |
| `jobs.mutants` | runs `cargo install cargo-nextest --version 0.9.152 --locked` in a step after the cache step and before both steps that run `sh scripts/mutants-rust.sh` |
| `jobs.parity` | has no step that names `nextest` |

## ADDED Requirements

### Requirement: Copy of the archive
osq's own records leave git when a database keeps them (ADR 035), and git keeps
their past. So a corpus test that reads the archive, its records or the living
specs they led to SHALL read them in the folder `scripts/archive-corpus.sh`
prints, and "this repository's archive" in such a scenario is that copy.

`sh scripts/archive-corpus.sh <folder>` SHALL print the path of a copy of
`decisions/`, `openspec/` and `osq.toml` as they were at the one commit it
names. The copy lies in `<folder>`, is made once, and is whole when its path is
printed, also when two tests ask at the same time. In a clone without that commit
it SHALL exit 1 and say `the corpus tests need commit <short hash>; run git fetch
--unshallow`. Every workflow job that runs these tests SHALL check out the full
history.

#### Scenario: The copy of the archive
- **WHEN** the script runs twice in a repository where a later commit removed a file, and once in one without the commit
- **THEN** the first two give one folder that holds the file, which the second run did not make again, and the last gives the error and no folder
