# Spec Delta: rust-core

## MODIFIED Requirements

### Requirement: Rust rebuild decisions
osq's decisions SHALL include the fourteen Rust rebuild ADRs 022 to 035, each
accepted, applying to the capability group `rust` through
`applies_to: [group:rust]`, so they govern every capability whose sidecar
names group `rust` and nothing under `src/`, naming `tests/rust-adrs.test.ts`
in its checks, and causing no decision problem. ADR 022 SHALL also name
`crates/core/tests/no_io.rs` and the linter kernel's crate layer corpus
test, ADR 023 the workspace lint and clippy settings tests and that same
corpus test, ADR 024 the linter kernel's link gate
tests, ADR 025 `crates/core/tests/event_corpus.rs`, and ADR 026 the specs
kernel's golden, validation, replay and parity tests and the linter
kernel's no-runtime-Node test. ADR 027, scheduling, SHALL also name core's
scheduler tests, the specs kernel's scope test and the loop kernel's
schedule and corpus tests.
ADR 028, the Feature trait, SHALL also name core's feature test.
ADR 029, config, SHALL also name the config kernel's file and role tests.
ADR 030, feature events, SHALL also name core's reaction test, the loop
kernel's delivery test and the storage kernel's durable write test.
ADR 031, the loop pass, SHALL also name the loop kernel's dependency, pass
step and pass conflict tests, core's land schedule test, the loop
kernel's land candidate and pass land tests, the archive feature's
reaction and delivery tests, and the retry feature's two conflict tests.
ADR 032, the loop runtime, SHALL also name the linter kernel's async
runtime corpus test, the loop kernel's lane test, the loop kernel's wake
tests, the linter kernel's notify corpus test, the harnesses kernel's
process group, stall, record, group stop, detached process and process
follow tests, the loop kernel's lock reaping, stray group, pass reaping,
lock adoption and pass adoption tests, the run feature's stall, reaped
lock and adoption tests, and the watch feature's loop, supervisor and
service tests.
ADR 033, Rust autopilot, SHALL also name the storage kernel's queue
approval test, the plan feature's queue approve test, the inbox
feature's queue items test, the headless planner's tests: the config
kernel's named planner test, the storage kernel's plan-run record test,
the plan feature's plan run worker and start tests and the lint feature's
plan reaction test, and autopilot's tests: the config kernel's autopilot
test, the storage kernel's autopilot record test, the plan feature's
autopilot step test, the loop kernel's pass autopilot test, the approve
feature's autopilot test, the doctor feature's autopilot test and the
inbox feature's autopilot planner test.
ADR 034, the Rust server, and ADR 035, the state database, SHALL also name
the linter kernel's state name corpus test. ADR 034 SHALL also name the core
operations test, the loop kernel's operation entry test, the linter kernel's
two tests of the server's layers and its corpus test of them, the server
crate's dispatch and HTTP tests, the linter kernel's `rusqlite` corpus
test, and the storage kernel's read model update property test.
The index SHALL link each once, and AGENTS.md's project rules block SHALL
not change, since none applies to all.

#### Scenario: Rust ADRs are accepted
- **WHEN** osq's own decisions are read with `readDecisions` and `DEFAULT_CONFIG`
- **THEN** each ADR below is listed and not ignored, with status `accepted`, `appliesTo` `["group:rust"]`, `governs` holding `rust-core`, and the checks of its row, `validateDecisions` reports no error and no warning, and `decisions/README.md` links its file exactly once:

| ADR | File | Checks |
|---|---|---|
| 022 | `022-rust-feature-crates.md` | `tests/rust-adrs.test.ts`, `crates/core/tests/no_io.rs`, `crates/kernel/linter/tests/crate_layers_corpus.rs` |
| 023 | `023-rust-code-style.md` | `tests/rust-adrs.test.ts`, `tests/rust-workspace-lints.test.ts`, `tests/rust-clippy-settings.test.ts`, `crates/kernel/linter/tests/crate_layers_corpus.rs` |
| 024 | `024-rust-link-enforcement.md` | `tests/rust-adrs.test.ts`, `crates/kernel/linter/tests/link_gates.rs`, `crates/kernel/linter/tests/link_gates_corpus.rs` |
| 025 | `025-rust-on-disk-format.md` | `tests/rust-adrs.test.ts`, `crates/core/tests/event_corpus.rs` |
| 026 | `026-openspec-in-rust.md` | `tests/rust-adrs.test.ts`, `crates/kernel/specs/tests/golden_corpus.rs`, `crates/kernel/specs/tests/validate_corpus.rs`, `crates/kernel/specs/tests/replay_corpus.rs`, `crates/kernel/specs/tests/openspec_validate_parity_corpus.rs`, `crates/kernel/specs/tests/openspec_archive_parity_corpus.rs`, `crates/kernel/linter/tests/node_spawn_corpus.rs` |
| 027 | `027-rust-scheduling.md` | `tests/rust-adrs.test.ts`, `crates/core/tests/schedule.rs`, `crates/core/tests/schedule_props.rs`, `crates/kernel/specs/tests/scope_files.rs`, `crates/kernel/loop/tests/active_schedule.rs`, `crates/kernel/loop/tests/schedule_corpus.rs` |
| 028 | `028-rust-feature-trait.md` | `tests/rust-adrs.test.ts`, `crates/core/tests/feature.rs` |
| 029 | `029-rust-config.md` | `tests/rust-adrs.test.ts`, `crates/kernel/config/tests/config_file.rs`, `crates/kernel/config/tests/roles.rs` |
| 030 | `030-rust-feature-events.md` | `tests/rust-adrs.test.ts`, `crates/core/tests/feature_reactions.rs`, `crates/kernel/loop/tests/delivery.rs`, `crates/kernel/storage/tests/durable_write.rs` |
| 031 | `031-rust-loop-pass.md` | `tests/rust-adrs.test.ts`, `crates/kernel/loop/tests/loop_dependencies.rs`, `crates/kernel/loop/tests/pass_steps.rs`, `crates/kernel/loop/tests/pass_conflicts.rs`, `crates/core/tests/land_schedule.rs`, `crates/kernel/loop/tests/land_candidates.rs`, `crates/kernel/loop/tests/pass_land.rs`, `crates/features/archive/tests/archive_reaction.rs`, `crates/features/archive/tests/archive_delivery.rs`, `crates/features/retry/tests/retry_conflict.rs`, `crates/features/retry/tests/retry_conflict_reopen.rs` |
| 032 | `032-rust-loop-runtime.md` | `tests/rust-adrs.test.ts`, `crates/kernel/linter/tests/async_runtime_corpus.rs`, `crates/kernel/loop/tests/pass_lanes.rs`, `crates/kernel/loop/tests/loop_wake.rs`, `crates/kernel/loop/tests/loop_wake_files.rs`, `crates/kernel/linter/tests/notify_users_corpus.rs`, `crates/kernel/harnesses/tests/process_groups.rs`, `crates/kernel/harnesses/tests/process_stall.rs`, `crates/kernel/harnesses/tests/process_records.rs`, `crates/features/run/tests/run_stall.rs`, `crates/kernel/harnesses/tests/process_stop.rs`, `crates/kernel/loop/tests/reap_locks.rs`, `crates/kernel/loop/tests/reap_strays.rs`, `crates/kernel/loop/tests/pass_reap.rs`, `crates/features/run/tests/run_reaped.rs`, `crates/kernel/harnesses/tests/process_detached.rs`, `crates/kernel/harnesses/tests/process_follow.rs`, `crates/kernel/loop/tests/reap_adoption.rs`, `crates/kernel/loop/tests/pass_adoption.rs`, `crates/features/run/tests/run_adoption.rs`, `crates/features/watch/tests/watch_loop.rs`, `crates/features/watch/tests/watch_supervisor.rs`, `crates/features/watch/tests/watch_service.rs` |
| 033 | `033-rust-autopilot.md` | `tests/rust-adrs.test.ts`, `crates/kernel/storage/tests/queue_approval.rs`, `crates/features/plan/tests/queue_approve.rs`, `crates/features/inbox/tests/inbox_queue.rs`, `crates/kernel/config/tests/planner_named.rs`, `crates/kernel/storage/tests/plan_run_record.rs`, `crates/features/plan/tests/plan_run_worker.rs`, `crates/features/plan/tests/plan_run_start.rs`, `crates/features/lint/tests/lint_plan_reaction.rs`, `crates/kernel/config/tests/config_autopilot.rs`, `crates/kernel/storage/tests/autopilot_records.rs`, `crates/features/plan/tests/queue_autopilot.rs`, `crates/kernel/loop/tests/pass_autopilot.rs`, `crates/features/approve/tests/approve_autopilot.rs`, `crates/features/doctor/tests/doctor_autopilot.rs`, `crates/features/inbox/tests/inbox_autopilot.rs` |
| 034 | `034-rust-server.md` | `tests/rust-adrs.test.ts`, `crates/kernel/linter/tests/state_names_corpus.rs`, `crates/core/tests/operations.rs`, `crates/kernel/loop/tests/operation_entry.rs`, `crates/kernel/linter/tests/crate_layers_server.rs`, `crates/kernel/linter/tests/server_layers.rs`, `crates/kernel/linter/tests/server_layers_corpus.rs`, `crates/apps/server/tests/dispatch.rs`, `crates/apps/server/tests/http.rs`, `crates/kernel/linter/tests/rusqlite_users_corpus.rs`, `crates/kernel/storage/tests/read_model_update_props.rs`, `crates/apps/server/tests/tools.rs`, `crates/apps/server/tests/mcp.rs`, `crates/apps/cli/tests/registry_tools.rs`, `crates/apps/cli/tests/mcp_cli.rs`, `crates/apps/server/tests/acts.rs`, `crates/apps/server/tests/taps.rs`, `crates/apps/server/tests/dashboard.rs`, `tests/install-osq-script.test.ts`, `crates/apps/server/tests/remote.rs`, `crates/apps/cli/tests/remote_cli.rs`, `crates/apps/cli/tests/registry_access.rs` |
| 035 | `035-rust-state-database.md` | `tests/rust-adrs.test.ts`, `crates/kernel/linter/tests/state_names_corpus.rs` |

#### Scenario: Rules block without the Rust ADRs
- **WHEN** `renderRulesBlock` renders osq's own decisions
- **THEN** no line ends in `ADR 022`, `ADR 023`, `ADR 024`, `ADR 025`, `ADR 026`, `ADR 027`, `ADR 028`, `ADR 029`, `ADR 030`, `ADR 031`, `ADR 032`, `ADR 033`, `ADR 034` or `ADR 035`, and `checkProjectRules` reports nothing

#### Scenario: Rust ADR check files exist
- **WHEN** every check file named by ADRs 022 to 035 is looked up from the repository root
- **THEN** each one exists

## ADDED Requirements

### Requirement: Local arguments
A `Command` SHALL hold public `local_arguments`, the arguments that keep one
call of it on the machine it was typed on. `Command::new` gives none, and the
builder `with_local_argument(argument)` adds one. `access_of(args) -> Access`
SHALL give `Local` when one of the arguments equals a local one, and the
command's `access` otherwise.

#### Scenario: Access of one call
- **WHEN** a test outside `osq-core` asks a command with the access `Read` and the local arguments `approve` and `--autopilot` for the access of the row's arguments, and a command with no access or local argument for that of none
- **THEN** the first gives the row's level, and the second `Local`:

| Arguments | Level |
|---|---|
| none | `Read` |
| `approved` | `Read` |
| `approve` | `Local` |
| `x`, `--autopilot` | `Local` |
| `approve`, `--autopilot` | `Local` |

### Requirement: Printed
`osq-core` SHALL hold `Printed`, what a command line prints: the texts
`stdout` and `stderr` and the exit `code: i32`, all public. It derives
`Clone`, `Debug`, `Default`, `PartialEq` and `Eq`.

#### Scenario: Nothing printed
- **WHEN** a test outside `osq-core` reads `Printed::default()`
- **THEN** both texts are empty and the code is 0
