## ADDED Requirements

### Requirement: Verify script nextest check
After the toolchain check and before any other cargo command,
`scripts/verify-rust.sh` SHALL read the version on the first line that
`cargo nextest --version` prints, its second word, and compare it number by
number with 0.9.152, the pinned cargo-nextest. When the command fails or
prints no version, the script SHALL print
`cargo-nextest is not installed; run cargo install cargo-nextest --version 0.9.152 --locked`
to standard error and exit 1. When the version is older, it SHALL print
`cargo-nextest <found> is older than 0.9.152; run cargo install cargo-nextest --version 0.9.152 --locked`
to standard error and exit 1. Either way it runs no other cargo command. An
equal or newer version passes.

#### Scenario: Verify script checks cargo-nextest
- **WHEN** `sh scripts/verify-rust.sh` runs with no `OSQ_DIFF` and a `cargo` on `PATH` that prints `cargo 1.99.1 (stub)` for `--version`, answers `nextest --version` as its row says without recording it, records its other arguments and exits 0
- **THEN** the script exits, prints to standard error and records cargo commands as given:

| `cargo nextest --version` | Exit | Standard error holds | Recorded cargo commands |
|---|---|---|---|
| prints `cargo-nextest 0.9.152 (26ebeda79 2026-11-13)` | 0 | neither line | `fmt --all --check` first, five in all |
| prints `cargo-nextest 0.9.153` | 0 | neither line | five |
| prints `cargo-nextest 0.10.0` | 0 | neither line | five |
| prints `cargo-nextest 1.0.0` | 0 | neither line | five |
| prints `cargo-nextest 0.9.151` | 1 | `cargo-nextest 0.9.151 is older than 0.9.152; run cargo install cargo-nextest --version 0.9.152 --locked` | none |
| prints `cargo-nextest 0.9.99` | 1 | `cargo-nextest 0.9.99 is older than 0.9.152; run cargo install cargo-nextest --version 0.9.152 --locked` | none |
| prints `cargo-nextest 0.8.200` | 1 | `cargo-nextest 0.8.200 is older than 0.9.152; run cargo install cargo-nextest --version 0.9.152 --locked` | none |
| prints nothing and exits 101 | 1 | `cargo-nextest is not installed; run cargo install cargo-nextest --version 0.9.152 --locked` | none |

## MODIFIED Requirements

### Requirement: Code ownership
<!-- source: crates/core/**, tests/rust-adrs.test.ts, tests/rust-ci.test.ts, tests/rust-verify-script.test.ts, tests/rust-verify-nextest.test.ts, scripts/verify-rust.sh, scripts/mutants-rust.sh, .cargo/mutants.toml, .github/workflows/rust.yml, rust-toolchain.toml, clippy.toml, tests/rust-clippy-settings.test.ts, tests/rust-workspace-lints.test.ts, tests/rust-workspace-settings.test.ts -->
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

### Requirement: Mutation script
`scripts/mutants-rust.sh` SHALL run cargo-mutants over the Rust workspace,
or over only the lines of the diff file its one argument names, keep the
output in a temporary folder outside the source tree, exit 0 when the diff
touches no Rust line, and exit non-zero when a mutant is missed or times out
or the unmutated tests fail. `.cargo/mutants.toml` SHALL hold an
`exclude_re` entry only for a mutant shown to be equivalent, with a comment
saying why. It SHALL set `test_tool = "nextest"`, so cargo-mutants runs each
mutant's tests with cargo-nextest, whether the script or a person starts it.

#### Scenario: rust-core has no missed mutants
- **WHEN** `sh scripts/mutants-rust.sh` runs with no argument on the repository
- **THEN** it exits 0, and the repository holds no `mutants.out` folder afterwards

#### Scenario: Mutation settings exclude nothing
- **WHEN** `.cargo/mutants.toml` is read
- **THEN** it holds no `exclude_re` entry with a pattern in it

#### Scenario: Mutation settings use nextest
- **WHEN** `.cargo/mutants.toml` is read
- **THEN** it holds the line `test_tool = "nextest"`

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

### Requirement: Verify script mutation step
`scripts/verify-rust.sh` SHALL run the format check, clippy, the rustdoc
check, the workspace tests under cargo-nextest with ignored corpus tests
included, and the doctests with `cargo test`, which cargo-nextest does not
run, then, when `OSQ_DIFF` is set and not empty, run
`sh scripts/mutants-rust.sh "$OSQ_DIFF"` and exit with its status, so a
missed mutant or timeout in the changed lines fails the verify. When
`OSQ_DIFF` is unset or empty, it SHALL print
`mutation check not run: OSQ_DIFF is not set` and exit 0 after the tests.

#### Scenario: Verify script steps
- **WHEN** `sh scripts/verify-rust.sh` runs with a `cargo` on `PATH` that prints `cargo 1.99.1 (stub)` for `--version`, prints `cargo-nextest 0.9.152 (stub)` for `nextest --version` without recording it, records its other arguments and exits with the status of its row for `mutants` and 0 otherwise
- **THEN** the script runs the cargo commands and exits as given:

| `OSQ_DIFF` | `mutants` status | cargo commands in order | Exit |
|---|---|---|---|
| a diff file | 0 | `fmt --all --check`, `clippy --workspace --all-targets --locked -- -D warnings`, `doc --workspace --no-deps --locked`, `nextest run --workspace --locked --run-ignored all`, `test --workspace --doc --locked`, then `mutants` with `--in-diff` and the diff file's path | 0 |
| a diff file | 2 | the same six | 2 |
| unset | 0 | `fmt --all --check`, `clippy --workspace --all-targets --locked -- -D warnings`, `doc --workspace --no-deps --locked`, `nextest run --workspace --locked --run-ignored all`, `test --workspace --doc --locked` | 0 |
| empty | 0 | the same five | 0 |

#### Scenario: Verify script names the missing diff
- **WHEN** `sh scripts/verify-rust.sh` runs with that recording `cargo` and no `OSQ_DIFF`
- **THEN** its output holds `mutation check not run: OSQ_DIFF is not set`

### Requirement: Corpus tests
A Rust test that reads data outside its own crate, such as the live archive,
SHALL be a corpus test: it lives in a test target `tests/<name>_corpus.rs`,
and every test in it carries `#[ignore = "corpus test: <reason>"]`, so
`scripts/verify-rust.sh` runs it and cargo-mutants does not. A corpus test
that runs the OpenSpec CLI is a parity test: its test target needs its
crate's `parity` feature, so `scripts/verify-rust.sh` does not build it, and
the Rust CI `parity` job runs it. Each requirement a corpus test proves SHALL
also have a fast test on the crate's own fixtures, which cargo-mutants runs.

#### Scenario: Corpus tests are marked
- **WHEN** every `crates/**/tests/*_corpus.rs` file is read
- **THEN** there is at least one, and every function marked `#[test]` in them also carries an `#[ignore = "corpus test: ` attribute

#### Scenario: Verify runs corpus tests
- **WHEN** `scripts/verify-rust.sh` is read
- **THEN** it holds the line `cargo nextest run --workspace --locked --run-ignored all`

### Requirement: Locked builds
Every cargo command of `scripts/verify-rust.sh` and of
`.github/workflows/rust.yml` that builds or tests the workspace, which is
each `cargo clippy`, `cargo doc`, `cargo nextest run` and `cargo test`,
SHALL pass `--locked`, so a `Cargo.lock` that does not match the manifests
fails the command instead of being rewritten. `cargo fmt`, `cargo install`
and `cargo mutants`, which works on a copy, stay as they are.

#### Scenario: Verify fails on a stale lock
- **WHEN** the corpus test in `crates/core/tests/verify_locked_corpus.rs` copies this repository's `scripts/verify-rust.sh` and `rust-toolchain.toml` and its own fixture workspace `tests/fixtures/locked/`, one member with no dependency and one test, into a new folder under `CARGO_TARGET_TMPDIR`, puts the row's lock there as `Cargo.lock`, and runs `sh scripts/verify-rust.sh` in that folder with no `OSQ_DIFF` and `CARGO_TARGET_DIR` set to a folder inside it
- **THEN** the script exits as the row says and `Cargo.lock` holds the same bytes as before:

| Lock | Exit | Stderr |
|---|---|---|
| the fixture's `Cargo.lock`, as cargo writes it for the fixture | 0 | anything |
| the fixture's `stale.lock`, which names no package | not 0 | holds `--locked` |

### Requirement: Verify script toolchain check
Before any other cargo command, `scripts/verify-rust.sh` SHALL compare
the version that `cargo --version` prints, its second word, with the
`channel` of `rust-toolchain.toml`. When they differ, it SHALL print
`cargo <found> is on PATH, but rust-toolchain.toml pins <pinned>; put rustup's cargo proxy first on PATH`
to standard error and exit 1 without running another cargo command, so a
`cargo` that ignores the toolchain file cannot lint with a different
clippy.

#### Scenario: Verify script refuses another toolchain
- **WHEN** `sh scripts/verify-rust.sh` runs with no `OSQ_DIFF` and a `cargo` on `PATH` that prints its row's text for `--version`, prints `cargo-nextest 0.9.152 (stub)` for `nextest --version` without recording it, records its other arguments and exits 0
- **THEN** the script exits, prints and runs the cargo commands as given:

| `cargo --version` prints | Exit | Output holds | Recorded cargo commands |
|---|---|---|---|
| `cargo 1.99.1 (stub)` | 0 | `mutation check not run: OSQ_DIFF is not set` | `fmt --all --check`, `clippy --workspace --all-targets --locked -- -D warnings`, `doc --workspace --no-deps --locked`, `nextest run --workspace --locked --run-ignored all`, `test --workspace --doc --locked` |
| `cargo 1.99.0 (stub)` | 1 | `cargo 1.99.0 is on PATH, but rust-toolchain.toml pins 1.99.1; put rustup's cargo proxy first on PATH` | none |
| `cargo 1.97.0 (stub)` | 1 | `cargo 1.97.0 is on PATH, but rust-toolchain.toml pins 1.99.1; put rustup's cargo proxy first on PATH` | none |

### Requirement: Verify script parity step
`sh scripts/verify-rust.sh` SHALL run the OpenSpec parity step after the
doctests and before the mutation check. The step SHALL run only when
`OSQ_DIFF` names a diff file holding a `diff --git` line whose `a/` or `b/`
path starts with `crates/kernel/specs/`. It SHALL then check that the
pinned OpenSpec, `OSQ_OPENSPEC_BIN` when set and not empty, else
`node_modules/.bin/openspec`, is an executable file, and SHALL run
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

### Requirement: Verify script rustdoc check
`scripts/verify-rust.sh` SHALL build the workspace's docs with
`cargo doc --workspace --no-deps --locked` and `RUSTDOCFLAGS` set to `-D warnings`,
after clippy and before the tests, so a broken intra-doc link, a redundant
link target or a public doc that links a private item fails the verify.
Clippy does not run rustdoc, so without this step those docs pass.

#### Scenario: Verify script denies rustdoc warnings
- **WHEN** `sh scripts/verify-rust.sh` runs with no `OSQ_DIFF` and a `cargo` on `PATH` that prints `cargo 1.99.1 (stub)` for `--version`, prints `cargo-nextest 0.9.152 (stub)` for `nextest --version` without recording it, records its other arguments, and records the value of `RUSTDOCFLAGS` it was given when its first argument is `doc`
- **THEN** the script exits 0, records `doc --workspace --no-deps --locked` once, as the third recorded command, and the recorded `RUSTDOCFLAGS` is `-D warnings`
