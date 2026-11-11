## ADDED Requirements

### Requirement: Land schedule
Core SHALL decide which archived change lands next with a pure rule, as
ADR 027 keeps scheduling in core and ADR 031 section 5 makes landing a
scheduled start. `LandCandidate` SHALL be public, exported from the crate
root, derive `Debug`, `Clone`, `PartialEq` and `Eq`, and hold `id: String`,
`mode: LandMode`, `stopped: bool`, whether a stop is recorded for the
change, `waiting_on: Vec<String>`, the changes it depends on that have not
landed, and `tried: bool`, whether a land was already tried on the commits
it has now.

`land_next(candidates: &[LandCandidate], landing: bool) -> Option<&str>`
SHALL give none when `landing` is true, since changes land one at a time,
and otherwise the `id` of the first candidate, in the order given, whose
`mode` is `LandMode::Auto`, which is not `stopped`, whose `waiting_on` is
empty and which is not `tried`, or none when there is no such candidate.
It reads no file and no clock.

#### Scenario: Next change to land
- **WHEN** `land_next` reads the row's candidates, written as id, mode and what else holds, with the row's `landing`
- **THEN** it gives the row's id:

| Candidates | Landing | Next |
|---|---|---|
| none | false | none |
| `002` auto | false | `002` |
| `002` auto | true | none |
| `002` manual | false | none |
| `002` auto stopped | false | none |
| `002` auto waiting on `001` | false | none |
| `002` auto tried | false | none |
| `002` manual; `003` auto stopped; `004` auto waiting on `002`; `005` auto tried; `006` auto; `007` auto | false | `006` |
| `007` auto; `006` auto | false | `007` |

## MODIFIED Requirements

### Requirement: Rust rebuild decisions
osq's decisions SHALL include the eleven Rust rebuild ADRs 022 to 032, each
accepted, applying to the capability group `rust` through
`applies_to: [group:rust]`, so they govern every capability whose sidecar
names group `rust` and nothing under `src/`, naming `tests/rust-adrs.test.ts`
in its checks, and causing no decision problem. ADR 022 SHALL also name
`crates/core/tests/no_io.rs`, ADR 023 the workspace lint and clippy
settings tests, ADR 024 the linter kernel's link gate
tests, ADR 025 `crates/core/tests/event_corpus.rs`, and ADR 026 the specs
kernel's golden, validation, replay and parity tests and the linter
kernel's no-runtime-Node test. ADR 027, scheduling, SHALL also name core's
scheduler tests and the loop kernel's scope, schedule and corpus tests.
ADR 028, the Feature trait, SHALL also name core's feature test.
ADR 029, config, SHALL also name the config kernel's file and role tests.
ADR 030, feature events, SHALL also name core's reaction test, the loop
kernel's delivery test and the storage kernel's durable write test.
ADR 031, the loop pass, SHALL also name the loop kernel's dependency, pass
step and pass conflict tests, core's land schedule test and the loop
kernel's land candidate and pass land tests.
ADR 032, the loop runtime, SHALL also name the linter kernel's async
runtime corpus test, the loop kernel's lane test, the loop kernel's wake
tests, the linter kernel's notify corpus test, the harnesses kernel's
process group, stall, record, group stop, detached process and process
follow tests, the loop kernel's lock reaping, stray group, pass reaping,
lock adoption and pass adoption tests, the run feature's stall, reaped
lock and adoption tests, and the watch feature's loop, supervisor and
service tests.
The index SHALL link each once, and AGENTS.md's project rules block SHALL
not change, since none applies to all.

#### Scenario: Rust ADRs are accepted
- **WHEN** osq's own decisions are read with `readDecisions` and `DEFAULT_CONFIG`
- **THEN** each ADR below is listed and not ignored, with status `accepted`, `appliesTo` `["group:rust"]`, `governs` holding `rust-core`, and the checks of its row, `validateDecisions` reports no error and no warning, and `decisions/README.md` links its file exactly once:

| ADR | File | Checks |
|---|---|---|
| 022 | `022-rust-feature-crates.md` | `tests/rust-adrs.test.ts`, `crates/core/tests/no_io.rs` |
| 023 | `023-rust-code-style.md` | `tests/rust-adrs.test.ts`, `tests/rust-workspace-lints.test.ts`, `tests/rust-clippy-settings.test.ts` |
| 024 | `024-rust-link-enforcement.md` | `tests/rust-adrs.test.ts`, `crates/kernel/linter/tests/link_gates.rs`, `crates/kernel/linter/tests/link_gates_corpus.rs` |
| 025 | `025-rust-on-disk-format.md` | `tests/rust-adrs.test.ts`, `crates/core/tests/event_corpus.rs` |
| 026 | `026-openspec-in-rust.md` | `tests/rust-adrs.test.ts`, `crates/kernel/specs/tests/golden_corpus.rs`, `crates/kernel/specs/tests/validate_corpus.rs`, `crates/kernel/specs/tests/replay_corpus.rs`, `crates/kernel/specs/tests/openspec_validate_parity_corpus.rs`, `crates/kernel/specs/tests/openspec_archive_parity_corpus.rs`, `crates/kernel/linter/tests/node_spawn_corpus.rs` |
| 027 | `027-rust-scheduling.md` | `tests/rust-adrs.test.ts`, `crates/core/tests/schedule.rs`, `crates/core/tests/schedule_props.rs`, `crates/kernel/loop/tests/scope_files.rs`, `crates/kernel/loop/tests/active_schedule.rs`, `crates/kernel/loop/tests/schedule_corpus.rs` |
| 028 | `028-rust-feature-trait.md` | `tests/rust-adrs.test.ts`, `crates/core/tests/feature.rs` |
| 029 | `029-rust-config.md` | `tests/rust-adrs.test.ts`, `crates/kernel/config/tests/config_file.rs`, `crates/kernel/config/tests/roles.rs` |
| 030 | `030-rust-feature-events.md` | `tests/rust-adrs.test.ts`, `crates/core/tests/feature_reactions.rs`, `crates/kernel/loop/tests/delivery.rs`, `crates/kernel/storage/tests/durable_write.rs` |
| 031 | `031-rust-loop-pass.md` | `tests/rust-adrs.test.ts`, `crates/kernel/loop/tests/loop_dependencies.rs`, `crates/kernel/loop/tests/pass_steps.rs`, `crates/kernel/loop/tests/pass_conflicts.rs`, `crates/core/tests/land_schedule.rs`, `crates/kernel/loop/tests/land_candidates.rs`, `crates/kernel/loop/tests/pass_land.rs` |
| 032 | `032-rust-loop-runtime.md` | `tests/rust-adrs.test.ts`, `crates/kernel/linter/tests/async_runtime_corpus.rs`, `crates/kernel/loop/tests/pass_lanes.rs`, `crates/kernel/loop/tests/loop_wake.rs`, `crates/kernel/loop/tests/loop_wake_files.rs`, `crates/kernel/linter/tests/notify_users_corpus.rs`, `crates/kernel/harnesses/tests/process_groups.rs`, `crates/kernel/harnesses/tests/process_stall.rs`, `crates/kernel/harnesses/tests/process_records.rs`, `crates/features/run/tests/run_stall.rs`, `crates/kernel/harnesses/tests/process_stop.rs`, `crates/kernel/loop/tests/reap_locks.rs`, `crates/kernel/loop/tests/reap_strays.rs`, `crates/kernel/loop/tests/pass_reap.rs`, `crates/features/run/tests/run_reaped.rs`, `crates/kernel/harnesses/tests/process_detached.rs`, `crates/kernel/harnesses/tests/process_follow.rs`, `crates/kernel/loop/tests/reap_adoption.rs`, `crates/kernel/loop/tests/pass_adoption.rs`, `crates/features/run/tests/run_adoption.rs`, `crates/features/watch/tests/watch_loop.rs`, `crates/features/watch/tests/watch_supervisor.rs`, `crates/features/watch/tests/watch_service.rs` |

#### Scenario: Rules block without the Rust ADRs
- **WHEN** `renderRulesBlock` renders osq's own decisions
- **THEN** no line ends in `ADR 022`, `ADR 023`, `ADR 024`, `ADR 025`, `ADR 026`, `ADR 027`, `ADR 028`, `ADR 029`, `ADR 030`, `ADR 031` or `ADR 032`, and `checkProjectRules` reports nothing

#### Scenario: Rust ADR check files exist
- **WHEN** every check file named by ADRs 022 to 032 is looked up from the repository root
- **THEN** each one exists
