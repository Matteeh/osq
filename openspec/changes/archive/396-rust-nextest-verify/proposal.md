---
title: Rust verify runs its tests with cargo-nextest
depends_on: []
verify: node -e "const c=require('child_process');for(const a of [['pnpm',['verify']],['sh',['scripts/verify-rust.sh']]]){const r=c.spawnSync(a[0],a[1],{stdio:'inherit'});if(r.status!==0)process.exit(1)}"
features:
  reads: [rust-harnesses, rust-linter, rust-doctor, rust-report]
---
## Goal

About 180 of verify's 234 seconds is `cargo test` running 425 test binaries
one after another, and every task and every archive pays it. cargo-nextest
runs the same 1523 tests in about 35 seconds on this machine. The verify
script runs them with it, checks that it is installed, and runs the doctests
it leaves out; cargo-mutants and CI use it too.

## Verify

The command runs `pnpm verify`, then `sh scripts/verify-rust.sh`. The first
proves the script's and CI's command lines against a recording cargo. The
second runs the format check, clippy, rustdoc, every Rust test under
cargo-nextest with the corpus tests, the doctests, and the mutation check on
the lines this change touches.

## Non-goals

- cargo-deny.
- Changing what any test checks; the five test files task 1 edits keep every assertion.
- The parity step's two `cargo test` calls, in the script and in CI; they run two test targets and stay as they are.
- A nextest config file, retries or JUnit output; the defaults run the suite.
- A gate that finds two tests sharing a scratch folder; since verify now runs every test in its own process, a clash fails verify.
- Installing cargo-nextest from a task; a human installs it.

## Surface

None

## Decisions

- ADR 022: it names cargo-nextest as a verification tool that fits the crate layout; this change starts using it. No crate boundary changes.
- ADR 023: the script and test edits loosen no lint.
- ADR 024: the mutation check keeps its rule, a missed mutant fails; only the tool that runs each mutant's tests changes. The new test names its scenario.
- ADR 025: no file formats change.
- ADR 026: the parity commands stay equal in the script and in CI.
- ADR 027: no scheduling changes.
- ADR 028: no feature changes.
- ADR 029: no config changes.
- ADR 030: no feature events change.
- ADR 031: no loop changes.
- ADR 032: no runtime changes.

## Assumptions

- cargo-nextest 0.9.152 is installed here and in the server clone; both printed that version on 2026-11-16. It is the pinned version, and a newer one passes the check.
- Four scratch folder clashes are all there are. Measured on 2026-11-16 on main (bd89d439) by running every test alone and recording the folders it makes under `target/tmp`, to four levels: `pi_harness_run.rs` (two tests, one counter per process), `node_spawns_workspace.rs` (compiled into two test binaries), `doctor_harness.rs` against `doctor_setup.rs` (row `opencode-missing`), and `query_json.rs` (two tests name `query-json-reals`). Only the first failed in practice, once in eight full runs.
- One other test failed, `manual_keeps` case `commit-fails`, in two of six full runs at 48 jobs on 16 cores and in none of eight at the default or at 32 jobs: `git status` showed no edit where one was expected. It names its folder by process id, so it is timing under heavy load and not a clash. Verify uses nextest's default, one job per core, and this change leaves the test alone.
- Under nextest cargo-mutants runs no doctest. The workspace has eight doctests in three core files; with `--test-tool nextest` every mutant in those files was caught (58 caught, 17 unviable).
- `test_tool = "nextest"` is the cargo-mutants 27.1.0 config key for its `--test-tool nextest` flag; task 3 checks it by running `cargo mutants --list` with the file.
- The lock fixture needs one test, because `cargo nextest run` fails on a workspace with no test.
- CI builds cargo-nextest with `cargo install`, as it does cargo-mutants; `Swatinem/rust-cache` keeps the binary between runs.

## Contract

The rust-core delta holds the contract. "Verify script nextest check" is
new. The requirements that quote the script's test command repeat it as
`cargo nextest run --workspace --locked --run-ignored all` followed by
`cargo test --workspace --doc --locked`, "Mutation script" gains the
`test_tool` setting, and "Rust CI mutation check" gains the install steps.

Tests that had to change because they shared a scratch folder with another,
all in task 1:

| File | Shared | Change |
|---|---|---|
| `crates/kernel/harnesses/tests/pi_harness_run.rs` | `pi_harness_run/settle-0` and `missing-key-2`, between `pi_start_arguments_and_defaults` and `pi_tasks_with_a_fake_pi` | the folder name holds the test's name |
| `crates/kernel/linter/tests/node_spawns.rs` | every `node-spawn-*` folder, because it compiles `node_spawns_workspace.rs` a second time | it no longer includes that file, which stays its own test target |
| `crates/features/doctor/tests/doctor_harness.rs`, `doctor_setup.rs` | `opencode-missing` | each puts its folders under one named after the file |
| `crates/features/report/tests/query_json.rs` | `query-json-reals`, between `golden_json_query_output` and `reals_as_javascript_writes_them` | the second test names its own folder |

Shared files: task 1 owns the five test files; task 2 owns the script, its
three TypeScript tests and core's two test paths; task 3 owns the workflow,
`.cargo/mutants.toml` and `tests/rust-ci.test.ts`. No file is shared.

## Human steps

### Before approval

- Install cargo-nextest 0.9.152 or newer where `osq watch` and the server run: `cargo install cargo-nextest --locked`. Done here and in the server clone on 2026-11-16.

### After landing

None
