## ADDED Requirements

### Requirement: Verify script parity step
`sh scripts/verify-rust.sh` SHALL run the OpenSpec parity step after the
workspace tests and before the mutation check. The step SHALL run only when
`OSQ_DIFF` names a diff file holding a `diff --git` line whose `a/` or `b/`
path starts with `crates/kernel/specs/`. It SHALL then check that the
pinned OpenSpec, `OSQ_OPENSPEC_BIN` when set and not empty, else
`node_modules/.bin/openspec`, is an executable file, and SHALL run
`cargo clippy -p osq-kernel-specs --features parity --all-targets -- -D
warnings`, then `cargo test -p osq-kernel-specs --features parity --test
openspec_validate_parity_corpus --test openspec_archive_parity_corpus --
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
- **THEN** it exits with the row's code, the cargo calls after `test --workspace -- --include-ignored` are the row's, and its output holds the row's line:

| `OSQ_DIFF` | `OSQ_OPENSPEC_BIN` | Code | Cargo calls after the workspace tests | Line |
|---|---|---|---|---|
| unset | an executable stub | 0 | none | `OpenSpec parity not run: OSQ_DIFF is not set` |
| a diff of `crates/core/src/lib.rs` | an executable stub | 0 | the `mutants` call | `OpenSpec parity not run: the diff touches nothing under crates/kernel/specs/` |
| a diff of `crates/kernel/specs/src/lib.rs` | an executable stub | 0 | the parity clippy call, the parity test call, then the `mutants` call | none |
| a diff of `crates/kernel/specs/src/lib.rs` | a path that does not exist | 1 | none | `OpenSpec parity needs the pinned OpenSpec at <that path>; run pnpm install` |

#### Scenario: Parity failure fails the script
- **WHEN** the script runs with a diff of `crates/kernel/specs/src/lib.rs`, an executable stub `OSQ_OPENSPEC_BIN`, and a cargo stub that exits 3 for any call holding `--features parity`
- **THEN** it exits 3 and makes no `mutants` call
