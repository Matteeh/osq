## ADDED Requirements

### Requirement: Workspace build settings
The root `Cargo.toml` SHALL set `debug = "line-tables-only"` in
`[profile.dev]`, so test binaries stay small and a backtrace still names
file and line. Its `rust-version` SHALL equal the `channel` of
`rust-toolchain.toml`. Every `[workspace.dependencies]` entry without a
`path` SHALL be named by at least one member's `Cargo.toml`, and no member's
`Cargo.toml` SHALL hold a table without an entry.

#### Scenario: Rust version equals the pinned toolchain
- **WHEN** the root `Cargo.toml` and `rust-toolchain.toml` are read
- **THEN** `rust-version` in `[workspace.package]` is the quoted `channel` of `[toolchain]`, which is `1.99.1`

#### Scenario: Dev profile keeps line tables only
- **WHEN** the root `Cargo.toml` is read
- **THEN** its `[profile.dev]` table sets `debug` to `"line-tables-only"`

#### Scenario: Backtraces name file and line
- **WHEN** a test in `crates/core/tests/backtrace_lines.rs` captures `std::backtrace::Backtrace::force_capture()` and writes it as text
- **THEN** the text holds `backtrace_lines.rs:` followed by the number of the line that captures it

#### Scenario: No unused workspace settings
- **WHEN** the root `Cargo.toml` and the `Cargo.toml` of every member in `[workspace] members` are read, comments left out
- **THEN** every `[workspace.dependencies]` key whose value holds no `path` starts a line of at least one member's manifest, `insta` is no such key, and no member's manifest has a table header followed by another table header or the end of the file

### Requirement: Locked builds
Every cargo command of `scripts/verify-rust.sh` and of
`.github/workflows/rust.yml` that builds or tests the workspace, which is
each `cargo clippy`, `cargo doc` and `cargo test`, SHALL pass `--locked`, so
a `Cargo.lock` that does not match the manifests fails the command instead
of being rewritten. `cargo fmt`, `cargo install` and `cargo mutants`, which
works on a copy, stay as they are.

#### Scenario: Verify fails on a stale lock
- **WHEN** the corpus test in `crates/core/tests/verify_locked_corpus.rs` copies this repository's `scripts/verify-rust.sh` and `rust-toolchain.toml` and its own fixture workspace `tests/fixtures/locked/`, one member with no dependency, into a new folder under `CARGO_TARGET_TMPDIR`, puts the row's lock there as `Cargo.lock`, and runs `sh scripts/verify-rust.sh` in that folder with no `OSQ_DIFF` and `CARGO_TARGET_DIR` set to a folder inside it
- **THEN** the script exits as the row says and `Cargo.lock` holds the same bytes as before:

| Lock | Exit | Stderr |
|---|---|---|
| the fixture's `Cargo.lock`, as cargo writes it for the fixture | 0 | anything |
| the fixture's `stale.lock`, which names no package | not 0 | holds `--locked` |

## MODIFIED Requirements

### Requirement: Code ownership
<!-- source: crates/core/**, tests/rust-adrs.test.ts, tests/rust-ci.test.ts, tests/rust-verify-script.test.ts, scripts/verify-rust.sh, scripts/mutants-rust.sh, .cargo/mutants.toml, .github/workflows/rust.yml, rust-toolchain.toml, clippy.toml, tests/rust-clippy-settings.test.ts, tests/rust-workspace-lints.test.ts, tests/rust-workspace-settings.test.ts -->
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

### Requirement: Verify script mutation step
`scripts/verify-rust.sh` SHALL run the format check, clippy, the rustdoc
check and the workspace tests with ignored corpus tests included, then, when
`OSQ_DIFF` is set and not empty, run `sh scripts/mutants-rust.sh "$OSQ_DIFF"`
and exit with its status, so a missed mutant or timeout in the changed lines
fails the verify. When `OSQ_DIFF` is unset or empty, it SHALL print
`mutation check not run: OSQ_DIFF is not set` and exit 0 after the tests.

#### Scenario: Verify script steps
- **WHEN** `sh scripts/verify-rust.sh` runs with a `cargo` on `PATH` that prints `cargo 1.99.1 (stub)` for `--version`, records its other arguments and exits with the status of its row for `mutants` and 0 otherwise
- **THEN** the script runs the cargo commands and exits as given:

| `OSQ_DIFF` | `mutants` status | cargo commands in order | Exit |
|---|---|---|---|
| a diff file | 0 | `fmt --all --check`, `clippy --workspace --all-targets --locked -- -D warnings`, `doc --workspace --no-deps --locked`, `test --workspace --locked -- --include-ignored`, then `mutants` with `--in-diff` and the diff file's path | 0 |
| a diff file | 2 | the same five | 2 |
| unset | 0 | `fmt --all --check`, `clippy --workspace --all-targets --locked -- -D warnings`, `doc --workspace --no-deps --locked`, `test --workspace --locked -- --include-ignored` | 0 |
| empty | 0 | the same four | 0 |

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
- **THEN** it holds the line `cargo test --workspace --locked -- --include-ignored`

### Requirement: Rust CI parity job
Rust CI SHALL run the specs kernel's OpenSpec parity tests in a `parity`
job of `.github/workflows/rust.yml`: against the pinned OpenSpec CLI that
`pnpm install --frozen-lockfile` installs, on each push and pull request
to main, and against `@fission-ai/openspec@latest`, installed outside the
lockfile, on the workflow's weekly schedule. A failure on the schedule
means osq and upstream OpenSpec have diverged.

#### Scenario: Rust CI runs the parity tests
- **WHEN** `.github/workflows/rust.yml` is read
- **THEN** its `parity` job holds each fact below:

| Fact |
|---|
| uses `actions/checkout@`, `pnpm/action-setup@`, `actions/setup-node@` with `node-version` 24 and `Swatinem/rust-cache@`, and runs `rustup toolchain install` |
| runs `pnpm install --frozen-lockfile` |
| runs `cargo clippy -p osq-kernel-specs --features parity --all-targets --locked -- -D warnings` |
| outside the schedule, runs `cargo test -p osq-kernel-specs --features parity --test openspec_validate_parity_corpus --test openspec_archive_parity_corpus --locked -- --include-ignored` with no `OSQ_OPENSPEC_BIN` |
| on the schedule, runs `npm install --prefix "$RUNNER_TEMP/openspec-latest" @fission-ai/openspec@latest`, then the same `cargo test` with `OSQ_OPENSPEC_BIN` set to the `openspec` binary under `openspec-latest/node_modules/.bin/` and `OPENSPEC_TELEMETRY` set to `0` |
| never runs `pnpm add` or `pnpm update` |

### Requirement: Verify script toolchain check
Before any other cargo command, `scripts/verify-rust.sh` SHALL compare
the version that `cargo --version` prints, its second word, with the
`channel` of `rust-toolchain.toml`. When they differ, it SHALL print
`cargo <found> is on PATH, but rust-toolchain.toml pins <pinned>; put rustup's cargo proxy first on PATH`
to standard error and exit 1 without running another cargo command, so a
`cargo` that ignores the toolchain file cannot lint with a different
clippy.

#### Scenario: Verify script refuses another toolchain
- **WHEN** `sh scripts/verify-rust.sh` runs with no `OSQ_DIFF` and a `cargo` on `PATH` that prints its row's text for `--version`, records its other arguments and exits 0
- **THEN** the script exits, prints and runs the cargo commands as given:

| `cargo --version` prints | Exit | Output holds | cargo commands after `--version` |
|---|---|---|---|
| `cargo 1.99.1 (stub)` | 0 | `mutation check not run: OSQ_DIFF is not set` | `fmt --all --check`, `clippy --workspace --all-targets --locked -- -D warnings`, `doc --workspace --no-deps --locked`, `test --workspace --locked -- --include-ignored` |
| `cargo 1.99.0 (stub)` | 1 | `cargo 1.99.0 is on PATH, but rust-toolchain.toml pins 1.99.1; put rustup's cargo proxy first on PATH` | none |
| `cargo 1.97.0 (stub)` | 1 | `cargo 1.97.0 is on PATH, but rust-toolchain.toml pins 1.99.1; put rustup's cargo proxy first on PATH` | none |

### Requirement: Verify script parity step
`sh scripts/verify-rust.sh` SHALL run the OpenSpec parity step after the
workspace tests and before the mutation check. The step SHALL run only when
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
- **WHEN** `sh scripts/verify-rust.sh` runs from the repository root with a recording cargo stub first on `PATH` that answers the pinned version and exits 0, and the row's `OSQ_DIFF` and `OSQ_OPENSPEC_BIN`
- **THEN** it exits with the row's code, the cargo calls after `test --workspace --locked -- --include-ignored` are the row's, and its output holds the row's line:

| `OSQ_DIFF` | `OSQ_OPENSPEC_BIN` | Code | Cargo calls after the workspace tests | Line |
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
- **WHEN** `sh scripts/verify-rust.sh` runs with no `OSQ_DIFF` and a `cargo` on `PATH` that prints `cargo 1.99.1 (stub)` for `--version`, records its other arguments, and records the value of `RUSTDOCFLAGS` it was given when its first argument is `doc`
- **THEN** the script exits 0, records `doc --workspace --no-deps --locked` once, as the third command after `--version`, and the recorded `RUSTDOCFLAGS` is `-D warnings`
