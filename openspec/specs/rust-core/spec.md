# rust-core Specification

## Purpose
The pure core of the Rust rewrite of osq: the typed `Event` enum that reads and
writes today's event logs as they are, the folds that turn a change's events
into task and change state, and the typestate gates that only approve and
archive can pass. Core does no IO and depends on nothing else in the
workspace.

## Requirements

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

### Requirement: Core does no IO
The `osq-core` crate SHALL depend only on `serde`, `serde_json` and `sha2` at
runtime, and no file under `crates/core/src/` SHALL name `std::fs`,
`std::process`, `std::env`, `std::net`, `std::thread`, `SystemTime` or
`Instant`. Tests and dev-dependencies are exempt.

#### Scenario: Core source names no IO module
- **WHEN** the `[dependencies]` table of `crates/core/Cargo.toml` and every `.rs` file under `crates/core/src/` are read
- **THEN** the table names exactly `serde`, `serde_json` and `sha2`, and no file contains `std::fs`, `std::process`, `std::env`, `std::net`, `std::thread`, `SystemTime` or `Instant`

### Requirement: Event types
The `Event` enum SHALL have exactly one variant per event type below, the
types today's osq writes to `.run/events/<task>.jsonl`, `change.jsonl` and
`validator.jsonl`. Each variant's data SHALL hold the fields below by their
JSON names, the required ones always and the optional ones only when the line
has them. A field marked `or null` SHALL also accept `null`. A nested object,
or an array of objects, SHALL keep its JSON value as written. Only Rust osq
writes `approved`, to `change.jsonl`, when it approves a change for the first
time or approves a steered change; its `hash` is the new seal and its
`targets` are the steering triggers' targets in order, each a task id or
`change`, as rust-approve "Steered approval" says. A first approval has no
targets, and its `planEditedAt` is when the plan's files were last edited, as
rust-approve "Approval time" says. Only the Rust loop writes `conflict_found` and `lane_failed`, to
`change.jsonl`, as rust-loop "Pass conflicts" and "Loop pass" say, and
`lock_reaped` and `stray_stopped`, to the task's `.run/events/<task>.jsonl`,
as rust-loop "Lock reaping" and "Stray groups" say.
Only the Rust plan feature writes `plan_ran`, and only the Rust lint
feature writes `plan_linted`, each to the change folder's `change.jsonl`, as
rust-plan "Plan run worker" and rust-lint "Plan run lint reaction" say. The
plan feature also writes `plan_asked`, to `planner.jsonl`, when a planner run
starts, with what the person wrote, as rust-plan "Planner talk" says.
Only TypeScript's watcher writes `trial_conflict`, to `change.jsonl`, when a
trial merge before a task spawns conflicts, as watcher-and-harness "Trial
merge before a task spawns" says. Rust osq reads it, so a change folder that
TypeScript wrote stays readable. Its `side` is the default branch or the other
change's folder, and its `kind` is `default-branch` or `change`.

| Type | Required data fields | Optional data fields |
|---|---|---|
| `tool` | `tool`, `summary` | |
| `tokens` | `promptTokens`, `candidateTokens` | `totalTokens`, `cachedTokens`, `reasoningTokens`, `cost`, `provider`, `model` |
| `text` | `text` | |
| `file_changed` | `path` | |
| `started` | | `harness`, `model`, `osqVersion`, `attempt`, `projectCommit` (or null), `commit`, `pid`, `timeoutSeconds`, `version`, `harnessVersion`, `harnessAuth`, `taskTitle`, `tier`, `scope`, `entry`, `skills` |
| `verify_ran` | `command` | `exitCode`, `duration`, `log`, `verifyCommand`, `output`, `phase`, `expected`, `mismatch`, `missingPaths`, `task` |
| `result_written` | `path` | `synthesized` |
| `exited` | `exitCode` | `pid`, `signal`, `timedOut`, `elapsedSeconds` |
| `exit_continued` | `exitCode` | |
| `measures` | `phase`, `scopeFiles`, `scopeLines`, `repoFiles`, `repoLines`, `importFanIn`, `proposalWords`, `taskWords`, `deltaRequirements`, `deltaScenarios` | `scopeResolver`, `changedFiles`, `changedLines`, `scopeHashes`, `dependencies`, `functionHashes` |
| `dependencies_added` | `added` | |
| `done` | `task` | |
| `done_manual` | `task`, `reason` | |
| `dead` | `task`, `reason` | |
| `regressed` | | `task`, `exitCode`, `duration`, `command`, `differingPaths`, `missingPaths`, `reason`, `attribution`, `recordedHash`, `currentHash`, `recordedResolver` (or null), `currentResolver`, `output`, `timedOut`, `verificationPassed` |
| `retry` | `target`, `reason`, `attempt` | `automatic` |
| `stuck` | `task`, `fingerprint` | |
| `harness_retry` | `phase`, `attempt` | `maxAttempts`, `delayMs`, `success`, `error` |
| `recertification` | `task`, `outcome`, `differingPaths`, `attribution`, `command`, `exitCode`, `timedOut`, `recordedHash`, `currentHash` | `output`, `attempt`, `reason`, `automatic` |
| `rejected` | `reason` | |
| `instructions_changed` | `changed` | |
| `baseline_ran` | `outcome`, `command`, `commit` (or null), `treeDigest` (or null), `exitCode`, `durationSeconds` | `reusedFrom`, `output` |
| `focused_ran` | `command`, `files`, `scenarios`, `outcome`, `exitCode`, `duration`, `timedOut`, `output` | |
| `format_ran` | `command`, `files`, `exitCode`, `duration`, `timedOut` | `output` |
| `mutation_ran` | `file`, `function`, `ranges`, `scenarios`, `tests`, `outcome`, `killed`, `survived`, `invalid`, `survivors`, `duration`, `exitCode` (or null) | `reason`, `output` |
| `validator_ran` | `outcome`, `harness`, `model`, `duration`, `exitCode` (or null), `scenarios`, `findings`, `restored` | `reason`, `output` |
| `auto_steer_ran` | `outcome`, `harness`, `model`, `duration`, `exitCode` (or null), `triggers`, `changed`, `restored` | `output` |
| `vcs_violation` | `moved`, `before`, `after` | |
| `scope_violation` | `files` | |
| `usage_limit` | | `resetsAt`, `error` |
| `paused` | `task`, `until`, `source` | `error` |
| `change_verify_rerun` | `rerun`, `tests`, `passed` | |
| `archived` | `archivePath` | `verification` |
| `synced` | `defaultBranch`, `commits`, `duration` | |
| `sync_stopped` | `reason`, `message`, `defaultBranch` | |
| `verification_recorded` | `outcome` | `note` (or null) |
| `approved` | `hash`, `targets` | `planEditedAt` |
| `conflict_found` | `against`, `paths` | |
| `lane_failed` | `message` | |
| `lock_reaped` | `task`, `reason`, `pid`, `startedAt` | |
| `stray_stopped` | `task`, `pid`, `pgid` | |
| `plan_asked` | `notes` (or null) | |
| `plan_ran` | `outcome`, `harness`, `model` (or null), `duration`, `exitCode` (or null), `changed` | `output` |
| `plan_linted` | `outcome`, `errors` | |
| `trial_conflict` | `side`, `kind`, `paths` | |

Each field below SHALL hold its enum, not a string. The enum's variants are
exactly the values in the table of "Reason and outcome values", the codes
TypeScript writes, except `PlanRunOutcome` and `PlanLintOutcome`, which only
Rust writes and whose values "Plan event lines" lists. Each variant SHALL read from and write back as its string.
Each enum SHALL list every variant in a constant `ALL`, in the table's order,
and `as_str` SHALL give a variant's string. A new value is a spec change.
The `reason` of `done_manual` and `rejected` stays free text.

| Field | Enum |
|---|---|
| `dead` `reason` | `DeadReason` |
| `lock_reaped` `reason` | `DeadReason` |
| `regressed` `reason` | `RegressionReason` |
| `retry` `reason` | `FailureReason` |
| `recertification` `outcome` | `RecertificationOutcome` |
| `recertification` `reason` | `RequeueReason` |
| `baseline_ran` `outcome` | `BaselineOutcome` |
| `focused_ran` `outcome` | `FocusedOutcome` |
| `mutation_ran` `outcome` | `MutationOutcome` |
| `mutation_ran` `reason` | `MutationReason` |
| `validator_ran` `outcome` | `ValidatorOutcome` |
| `validator_ran` `reason` | `ValidatorReason` |
| `auto_steer_ran` `outcome` | `AutoSteerOutcome` |
| `sync_stopped` `reason` | `SyncStopReason` |
| `verification_recorded` `outcome` | `VerificationOutcome` |
| `plan_ran` `outcome` | `PlanRunOutcome` |
| `plan_linted` `outcome` | `PlanLintOutcome` |

#### Scenario: Every event type parses
- **WHEN** a line `{"type":<type>,"timestamp":"2026-10-17T10:00:00.000Z","data":<data>}` is parsed for each row below
- **THEN** the result is the row's variant with the line's timestamp, and writing it back gives a JSON value equal to the line:

| Type | Data | Variant |
|---|---|---|
| `tool` | `{"tool":"bash","summary":"ls"}` | `Tool` |
| `tokens` | `{"promptTokens":10,"candidateTokens":2}` | `Tokens` |
| `text` | `{"text":"hi"}` | `Text` |
| `file_changed` | `{"path":"crates/core/src/lib.rs"}` | `FileChanged` |
| `started` | `{}` | `Started` |
| `verify_ran` | `{"command":"cargo test"}` | `VerifyRan` |
| `result_written` | `{"path":".run/results/1.md"}` | `ResultWritten` |
| `exited` | `{"exitCode":0}` | `Exited` |
| `exit_continued` | `{"exitCode":1}` | `ExitContinued` |
| `measures` | `{"phase":"start","scopeFiles":1,"scopeLines":2,"repoFiles":3,"repoLines":4,"importFanIn":0,"proposalWords":5,"taskWords":6,"deltaRequirements":1,"deltaScenarios":2}` | `Measures` |
| `dependencies_added` | `{"added":[{"file":"Cargo.toml","name":"serde"}]}` | `DependenciesAdded` |
| `done` | `{"task":"1"}` | `Done` |
| `done_manual` | `{"task":"1","reason":"by hand"}` | `DoneManual` |
| `dead` | `{"task":"1","reason":"verify_red"}` | `Dead` |
| `regressed` | `{"task":"1"}` | `Regressed` |
| `retry` | `{"target":"1","reason":"verify_red","attempt":2}` | `Retry` |
| `stuck` | `{"task":"1","fingerprint":"abc"}` | `Stuck` |
| `harness_retry` | `{"phase":"start","attempt":1}` | `HarnessRetry` |
| `recertification` | `{"task":"1","outcome":"passed","differingPaths":[],"attribution":[],"command":"cargo test","exitCode":0,"output":"","timedOut":false,"recordedHash":"a","currentHash":"b"}` | `Recertification` |
| `rejected` | `{"reason":"wrong idea"}` | `Rejected` |
| `instructions_changed` | `{"changed":["AGENTS.md"]}` | `InstructionsChanged` |
| `baseline_ran` | `{"outcome":"passed","command":"pnpm verify","commit":null,"treeDigest":null,"exitCode":0,"durationSeconds":12}` | `BaselineRan` |
| `focused_ran` | `{"command":"c","files":[],"scenarios":[],"outcome":"passed","exitCode":0,"duration":1,"timedOut":false,"output":""}` | `FocusedRan` |
| `format_ran` | `{"command":"c","files":[],"exitCode":0,"duration":1,"timedOut":false}` | `FormatRan` |
| `mutation_ran` | `{"file":"a.ts","function":"f","ranges":[],"scenarios":[],"tests":[],"outcome":"measured","killed":1,"survived":0,"invalid":0,"survivors":[],"duration":3,"exitCode":null}` | `MutationRan` |
| `validator_ran` | `{"outcome":"validated","harness":"claude","model":"m","duration":5,"exitCode":0,"scenarios":2,"findings":[],"restored":[]}` | `ValidatorRan` |
| `auto_steer_ran` | `{"outcome":"ready","harness":"claude","model":"m","duration":5,"exitCode":null,"triggers":[],"changed":[],"restored":[]}` | `AutoSteerRan` |
| `vcs_violation` | `{"moved":[],"before":{"head":null,"branch":null,"index":"i","stash":[]},"after":{"head":null,"branch":null,"index":"i","stash":[]}}` | `VcsViolation` |
| `scope_violation` | `{"files":["src/a.ts"]}` | `ScopeViolation` |
| `usage_limit` | `{}` | `UsageLimit` |
| `paused` | `{"task":"1","until":"2026-10-17T12:00:00.000Z","source":"harness"}` | `Paused` |
| `change_verify_rerun` | `{"rerun":1,"tests":[],"passed":true}` | `ChangeVerifyRerun` |
| `archived` | `{"archivePath":"openspec/changes/archive/204-rust-core"}` | `Archived` |
| `synced` | `{"defaultBranch":"main","commits":2,"duration":300}` | `Synced` |
| `sync_stopped` | `{"reason":"sync_conflict","message":"m","defaultBranch":"main"}` | `SyncStopped` |
| `verification_recorded` | `{"outcome":"passed"}` | `VerificationRecorded` |

#### Scenario: Reason and outcome values
- **WHEN** each enum's `ALL` is read
- **THEN** the `as_str` of its variants, in order, are exactly the row's values, and each variant writes as that JSON string and reads back from it as the same variant:

| Enum | Values, in order |
|---|---|
| `DeadReason` | `spec_conflict`, `already_running`, `no_result`, `verify_red`, `verify_precondition`, `verify_path_missing`, `entry_missing`, `denied_dependency`, `change_verify_red`, `crashed`, `timeout`, `provider_unavailable`, `undeclared_test_change`, `blocked`, `baseline_red`, `regressed`, `vcs_violation`, `scope_violation`, `own_folder_path` |
| `RegressionReason` | `verify_red`, `verify_path_missing`, `scope_regression`, `worktree_off_branch`, `worktree_dirty`, `commit_failed`, `dependency_changed`, `dependency_diverged`, `stack_cut_failed`, `sync_conflict`, `requirement_changed`, `sync_verify_red`, `sync_failed` |
| `FailureReason` | `spec_conflict`, `already_running`, `no_result`, `verify_red`, `verify_precondition`, `verify_path_missing`, `entry_missing`, `denied_dependency`, `change_verify_red`, `crashed`, `timeout`, `provider_unavailable`, `undeclared_test_change`, `blocked`, `baseline_red`, `regressed`, `vcs_violation`, `scope_violation`, `own_folder_path`, `scope_regression`, `worktree_off_branch`, `worktree_dirty`, `commit_failed`, `dependency_changed`, `dependency_diverged`, `stack_cut_failed`, `sync_conflict`, `requirement_changed`, `sync_verify_red`, `sync_failed`, `dead` |
| `RequeueReason` | `scope_regression` |
| `MutationReason` | `range_unknown`, `timed_out`, `command_failed`, `report_invalid`, `budget` |
| `ValidatorReason` | `no_base`, `no_scenarios` |
| `SyncStopReason` | `sync_conflict`, `requirement_changed`, `sync_verify_red`, `sync_failed` |
| `RecertificationOutcome` | `passed`, `requeued` |
| `BaselineOutcome` | `passed`, `failed`, `reused` |
| `FocusedOutcome` | `passed`, `problem`, `failed` |
| `MutationOutcome` | `measured`, `not_measured` |
| `ValidatorOutcome` | `validated`, `failed`, `timed_out`, `unreadable`, `not_run` |
| `AutoSteerOutcome` | `running`, `ready`, `unchanged`, `lint_red`, `failed`, `timed_out` |
| `VerificationOutcome` | `passed`, `failed` |

#### Scenario: Approved event lines
- **WHEN** the line `{"type":"approved","timestamp":"2026-10-25T10:00:00.000Z","data":{"hash":"sha256:ab","targets":["change","2"]}}` is parsed, and then the same line with the row's data
- **THEN** the first gives `Event::Approved` whose `ApprovedData` holds the `hash` `sha256:ab` and the `targets` `change` and `2`, its `kind()` is `EventKind::Approved` named `approved`, and writing it back gives a JSON value equal to the line; each row's line gives the row's result:

| Data | Result |
|---|---|
| `{"hash":"sha256:ab","targets":[]}` | `Event::Approved` with no targets |
| `{"hash":"sha256:ab","targets":[],"planEditedAt":"2026-10-25T09:00:00.000Z"}` | `Event::Approved` with no targets and that `plan_edited_at`, and writing it back gives an equal JSON value |
| `{"hash":"sha256:ab"}` | `EventError` |
| `{"targets":["1"]}` | `EventError` |
| `{"hash":"sha256:ab","targets":["1"],"extra":1}` | `EventError` |

#### Scenario: Loop event lines
- **WHEN** the line `{"type":<type>,"timestamp":"2026-11-04T10:00:00.000Z","data":<data>}` is parsed for each row below
- **THEN** it gives the row's result; for an event, its `kind()` is the row's kind, named as the line's `type`, and writing it back gives a JSON value equal to the line:

| Type | Data | Result |
|---|---|---|
| `conflict_found` | `{"against":"main","paths":["src/a.rs"]}` | `Event::ConflictFound` with `against` `main` and `paths` `src/a.rs`, kind `EventKind::ConflictFound` |
| `conflict_found` | `{"against":"osq/001-a","paths":[]}` | `Event::ConflictFound` with `against` `osq/001-a` and no paths, kind `EventKind::ConflictFound` |
| `conflict_found` | `{"against":"main"}` | `EventError` |
| `conflict_found` | `{"against":"main","paths":["a"],"extra":1}` | `EventError` |
| `lane_failed` | `{"message":"lane panicked: boom"}` | `Event::LaneFailed` with `message` `lane panicked: boom`, kind `EventKind::LaneFailed` |
| `lane_failed` | `{}` | `EventError` |

#### Scenario: Reap event lines
- **WHEN** the line `{"type":<type>,"timestamp":"2026-11-05T10:00:00.000Z","data":<data>}` is parsed for each row below
- **THEN** it gives the row's result; for an event, its `kind()` is the row's kind, named as the line's `type`, and writing it back gives a JSON value equal to the line:

| Type | Data | Result |
|---|---|---|
| `lock_reaped` | `{"task":"1","reason":"crashed","pid":4242,"startedAt":1762336800000}` | `Event::LockReaped` with `task` `1`, `reason` `DeadReason::Crashed`, `pid` 4242 and `startedAt` 1762336800000, kind `EventKind::LockReaped` |
| `lock_reaped` | `{"task":"2","reason":"timeout","pid":0,"startedAt":0}` | `Event::LockReaped` with `task` `2`, `reason` `DeadReason::Timeout`, `pid` 0 and `startedAt` 0, kind `EventKind::LockReaped` |
| `lock_reaped` | `{"task":"1","reason":"crashed","pid":4242}` | `EventError` |
| `lock_reaped` | `{"task":"1","reason":"sleepy","pid":4242,"startedAt":1}` | `EventError` |
| `stray_stopped` | `{"task":"1","pid":4243,"pgid":4243}` | `Event::StrayStopped` with `task` `1`, `pid` 4243 and `pgid` 4243, kind `EventKind::StrayStopped` |
| `stray_stopped` | `{"task":"1","pid":4243,"pgid":4243,"extra":1}` | `EventError` |

#### Scenario: Plan event lines
- **WHEN** the line `{"type":<type>,"timestamp":"2026-11-21T10:00:00.000Z","data":<data>}` is parsed for each row below, and `PlanRunOutcome::ALL` and `PlanLintOutcome::ALL` are read
- **THEN** each line gives the row's result; for an event, its `kind()` is the row's kind, named as the line's `type`, and writing it back gives a JSON value equal to the line; the `as_str` of `PlanRunOutcome::ALL` are `planned`, `unchanged`, `failed`, `timed_out` in that order, and of `PlanLintOutcome::ALL` are `ready`, `lint_red`:

| Type | Data | Result |
|---|---|---|
| `plan_ran` | `{"outcome":"planned","harness":"pi","model":"m","duration":12,"exitCode":0,"changed":["proposal.md","tasks/1.md"]}` | `Event::PlanRan` with `outcome` `PlanRunOutcome::Planned`, `model` `m`, `exitCode` 0 and the two changed paths, kind `EventKind::PlanRan` |
| `plan_ran` | `{"outcome":"timed_out","harness":"pi","model":null,"duration":1800,"exitCode":null,"changed":[],"output":"timed out"}` | `Event::PlanRan` with `outcome` `PlanRunOutcome::TimedOut`, no model, no exit code, no changed paths and `output` `timed out`, kind `EventKind::PlanRan` |
| `plan_ran` | `{"outcome":"ready","harness":"pi","model":"m","duration":1,"exitCode":0,"changed":[]}` | `EventError` |
| `plan_ran` | `{"outcome":"planned","harness":"pi","model":"m","duration":1,"exitCode":0}` | `EventError` |
| `plan_linted` | `{"outcome":"lint_red","errors":["proposal.md: missing ## Surface"]}` | `Event::PlanLinted` with `outcome` `PlanLintOutcome::LintRed` and one error, kind `EventKind::PlanLinted` |
| `plan_linted` | `{"outcome":"ready","errors":[]}` | `Event::PlanLinted` with `outcome` `PlanLintOutcome::Ready` and no errors, kind `EventKind::PlanLinted` |
| `plan_linted` | `{"outcome":"ready"}` | `EventError` |
| `plan_linted` | `{"outcome":"ready","errors":[],"extra":1}` | `EventError` |

#### Scenario: Plan asked lines
- **WHEN** a `plan_asked` line with the row's data is parsed
- **THEN** it gives the row's result; an event's kind is `EventKind::PlanAsked`, named `plan_asked`, and writing it back gives an equal JSON value:

| Data | Result |
|---|---|
| `{"notes":"Make it small"}` | `Event::PlanAsked` with those notes |
| `{"notes":null}` | `Event::PlanAsked` without notes |
| `{}`, `{"notes":1}` or `{"notes":null,"extra":1}` | `EventError` |

#### Scenario: Trial conflict event lines
- **WHEN** each line below is parsed, with the timestamp `2026-12-23T14:22:53.753Z`
- **THEN** it gives the row's result, and a line that parses writes back as a JSON value equal to the line and its kind is named `trial_conflict`:

| Data of a `trial_conflict` line | Result |
|---|---|
| `{"side":"main","kind":"default-branch","paths":["crates/a.rs"]}` | `TrialConflict` with side `main`, kind `default-branch` and that one path |
| `{"side":"012-other","kind":"change","paths":[]}` | `TrialConflict` with side `012-other`, kind `change` and no paths |
| `{"side":"main","kind":"change"}` | refused as invalid data of `trial_conflict` |
| `{"side":"main","kind":"change","paths":[],"extra":1}` | refused as invalid data of `trial_conflict` |

### Requirement: Event lines round-trip
`parse_event_line` SHALL read one JSON line with exactly the keys `type`,
`timestamp` and `data` into an `Envelope` that holds the timestamp as written
and the `Event`. `event_line` SHALL write an `Envelope` back as one JSON line
whose JSON value equals the line it was read from: an optional field absent on
read stays absent, a `null` stays `null`, and a number keeps its value, so `56`
stays `56` and `55.94` stays `55.94`.

#### Scenario: Archived event logs round-trip
- **WHEN** every non-empty line of every `.run/events/*.jsonl` file of each change folder directly under `openspec/changes/archive/` is parsed and written back
- **THEN** every line parses, and each written line's JSON value equals the original line's JSON value

#### Scenario: Absent, null and numbers stay as written
- **WHEN** each line below is parsed and written back
- **THEN** the written line's JSON value equals the line:

| Line |
|---|
| `{"type":"regressed","timestamp":"2026-10-17T10:00:00.000Z","data":{"task":"1"}}` |
| `{"type":"regressed","timestamp":"2026-10-17T10:00:00.000Z","data":{"task":"1","recordedResolver":null}}` |
| `{"type":"started","timestamp":"2026-10-17T10:00:00.000Z","data":{"projectCommit":null}}` |
| `{"type":"verification_recorded","timestamp":"2026-10-17T10:00:00.000Z","data":{"outcome":"passed","note":null}}` |
| `{"type":"verify_ran","timestamp":"2026-10-17T10:00:00.000Z","data":{"command":"pnpm verify","exitCode":0,"duration":56}}` |
| `{"type":"verify_ran","timestamp":"2026-10-17T10:00:00.000Z","data":{"command":"pnpm verify","exitCode":0,"duration":55.94}}` |
| `{"type":"done","timestamp":"2026-10-17T10:00:00Z","data":{"task":"1"}}` |

#### Scenario: Sync recertification without output
- **WHEN** the line `{"type":"recertification","timestamp":"2026-10-21T13:15:02.371Z","data":{"task":"2","outcome":"passed","differingPaths":["Cargo.lock (modified)"],"attribution":[{"path":"Cargo.lock (modified)","attribution":"sync"}],"command":"cargo test -p osq-kernel-harnesses","exitCode":0,"timedOut":false,"recordedHash":"sha256:b7","currentHash":"sha256:3d","automatic":true}`, which TypeScript's sync recertification writes, is parsed and written back
- **THEN** it parses to `Event::Recertification` with outcome `passed`, no `output` and `automatic` `true`, and the written line's JSON value equals the line and holds no `output` key

### Requirement: Event read errors
`parse_event_line` SHALL refuse a line it cannot read exactly, with an
`EventError` of one of four kinds, and SHALL never skip a line or guess: `NotJson`
when the line is not one JSON object, `InvalidEnvelope` when its keys are not
exactly `type`, `timestamp` and `data` or `type` or `timestamp` is not a
string, `UnknownType` naming the type when `type` is not in the table of
"Event types", and `InvalidData` naming the type when `data` lacks a required
field, holds a field the type does not list, holds a value of the wrong
JSON kind, or holds a reason or outcome string outside its enum's values in
"Reason and outcome values", compared byte for byte. Each `EventError` SHALL
display as the message of its kind.

#### Scenario: Lines that are refused
- **WHEN** each line below is parsed
- **THEN** the result is the error of its row:

| Line | Error |
|---|---|
| `not json` | `NotJson` |
| `[1,2]` | `NotJson` |
| `{"type":"done","data":{"task":"1"}}` | `InvalidEnvelope` |
| `{"type":"done","timestamp":"2026-10-17T10:00:00.000Z","data":{"task":"1"},"extra":1}` | `InvalidEnvelope` |
| `{"type":"launched","timestamp":"2026-10-17T10:00:00.000Z","data":{}}` | `UnknownType` naming `launched` |
| `{"type":"done","timestamp":"2026-10-17T10:00:00.000Z","data":{}}` | `InvalidData` naming `done` |
| `{"type":"done","timestamp":"2026-10-17T10:00:00.000Z","data":{"task":"1","extra":true}}` | `InvalidData` naming `done` |
| `{"type":"done","timestamp":"2026-10-17T10:00:00.000Z","data":{"task":1}}` | `InvalidData` naming `done` |

#### Scenario: Values outside their set are refused
- **WHEN** each line below is parsed
- **THEN** the result is `InvalidData` naming the row's type:

| Line | Type |
|---|---|
| `{"type":"dead","timestamp":"2026-10-17T10:00:00.000Z","data":{"task":"1","reason":"verify_failed"}}` | `dead` |
| `{"type":"dead","timestamp":"2026-10-17T10:00:00.000Z","data":{"task":"1","reason":" verify_red "}}` | `dead` |
| `{"type":"dead","timestamp":"2026-10-17T10:00:00.000Z","data":{"task":"1","reason":""}}` | `dead` |
| `{"type":"retry","timestamp":"2026-10-17T10:00:00.000Z","data":{"target":"1","reason":"human","attempt":2}}` | `retry` |
| `{"type":"regressed","timestamp":"2026-10-17T10:00:00.000Z","data":{"task":"1","reason":"scope_changed"}}` | `regressed` |
| `{"type":"baseline_ran","timestamp":"2026-10-17T10:00:00.000Z","data":{"outcome":"green","command":"pnpm verify","commit":null,"treeDigest":null,"exitCode":0,"durationSeconds":12}}` | `baseline_ran` |
| `{"type":"sync_stopped","timestamp":"2026-10-17T10:00:00.000Z","data":{"reason":"dirty","message":"m","defaultBranch":"main"}}` | `sync_stopped` |
| `{"type":"verification_recorded","timestamp":"2026-10-17T10:00:00.000Z","data":{"outcome":"Passed"}}` | `verification_recorded` |

#### Scenario: Read error messages
- **WHEN** each error below is displayed
- **THEN** its text is the message of its row:

| Error | Message |
|---|---|
| `NotJson` | `line is not one JSON object` |
| `InvalidEnvelope` | `line is not a type/timestamp/data envelope` |
| `UnknownType` naming `launched` | ``unknown event type `launched` `` |
| `InvalidData` naming `done` | ``invalid data for event type `done` `` |

### Requirement: Event streams
`Stream::from_file_name` SHALL name the stream an events file holds:
`<n>.jsonl` with a task id `<n>` is that task's stream, `change.jsonl` the
change stream and `validator.jsonl` the validator stream; any other name has
no stream. A `TaskId` SHALL order by its leading number first and then by its
text, as the TypeScript `compareNumericPrefix` does, and SHALL display as its
text.

#### Scenario: File names and task order
- **WHEN** each file name below is read as a stream
- **THEN** the stream is as given:

| File name | Stream |
|---|---|
| `1.jsonl` | task `1` |
| `12.jsonl` | task `12` |
| `change.jsonl` | change |
| `validator.jsonl` | validator |
| `notes.txt` | none |
| `.jsonl` | none |

#### Scenario: Task ids sort by number
- **WHEN** the task ids `10`, `2` and `1` are sorted
- **THEN** the order is `1`, `2`, `10`

#### Scenario: Task ids with one number sort by text
- **WHEN** the task ids `2b`, `10`, `2a` and `1` are sorted
- **THEN** the order is `1`, `2a`, `2b`, `10`

#### Scenario: Task id text
- **WHEN** the task id `12` is displayed
- **THEN** its text is `12`

### Requirement: Task fold
`apply_task(state, &event)` SHALL be a pure function that returns the next
`TaskState` of one task stream: its `TaskStatus` (`Pending`, `Running`,
`Done`, `Dead` or `Regressed`), its attempt number, its last reason, and the
time a pause lasts until. A new task starts `Pending` with attempt 0, no
reason and no pause. The task the stream belongs to is the stream's own, so
the fold reads no `task` field to find it. An event type not in the table
below leaves the state unchanged. The reason SHALL be a `FailureReason`:
every `DeadReason`, `RegressionReason` and `RequeueReason` converts into the
`FailureReason` with the same string through `From`. The fold SHALL match
every `RecertificationOutcome` by name, with no catch-all arm.

| Event | Next state |
|---|---|
| `started` | `Running`; attempt is `data.attempt` when present, else the attempt before plus 1; the pause is cleared |
| `done`, `done_manual` | `Done`; the reason is cleared |
| `dead` | `Dead`; the reason is `data.reason` |
| `retry` | `Pending`; the reason is `data.reason`; the attempt is unchanged |
| `regressed` | `Regressed`; the reason is `data.reason` when present, else unchanged |
| `recertification` with `outcome` `passed` | `Done`; the reason is cleared |
| `recertification` with `outcome` `requeued` | `Pending`; the reason is `data.reason` when present, else unchanged |
| `paused` | `Pending`; the pause lasts until `data.until` |

#### Scenario: Task transitions
- **WHEN** each event below is applied to the state before it
- **THEN** the state after it is as given:

| State before | Event data | State after |
|---|---|---|
| `Pending`, attempt 0 | `started` `{"attempt":1}` | `Running`, attempt 1 |
| `Pending`, attempt 1 | `started` `{}` | `Running`, attempt 2 |
| `Running`, attempt 1 | `exited` `{"exitCode":0}` | `Running`, attempt 1 |
| `Running`, attempt 1 | `tool` `{"tool":"bash","summary":"ls"}` | `Running`, attempt 1 |
| `Running`, attempt 1 | `done` `{"task":"1"}` | `Done`, attempt 1, no reason |
| `Running`, attempt 1 | `done_manual` `{"task":"1","reason":"by hand"}` | `Done`, attempt 1, no reason |
| `Running`, attempt 1 | `dead` `{"task":"1","reason":"verify_red"}` | `Dead`, attempt 1, reason `verify_red` |
| `Dead`, reason `verify_red` | `stuck` `{"task":"1","fingerprint":"abc"}` | `Dead`, reason `verify_red` |
| `Dead`, attempt 1, reason `verify_red` | `retry` `{"target":"1","reason":"verify_red","attempt":2}` | `Pending`, attempt 1, reason `verify_red` |
| `Done`, attempt 1 | `regressed` `{"task":"1","reason":"scope_regression"}` | `Regressed`, attempt 1, reason `scope_regression` |
| `Regressed`, reason `scope_regression` | `recertification` with `outcome` `passed` | `Done`, no reason |
| `Regressed`, reason `worktree_dirty` | `recertification` with `outcome` `requeued` and `reason` `scope_regression` | `Pending`, reason `scope_regression` |
| `Running`, attempt 1 | `paused` `{"task":"1","until":"2026-10-17T12:00:00.000Z","source":"harness"}` | `Pending`, attempt 1, paused until `2026-10-17T12:00:00.000Z` |
| `Pending`, attempt 1, paused until `2026-10-17T12:00:00.000Z` | `started` `{"attempt":2}` | `Running`, attempt 2, no pause |

#### Scenario: Done clears an earlier reason
- **WHEN** each event below is applied to a `Regressed` task with attempt 1 and reason `scope_regression`
- **THEN** the state after it is as given:

| Event data | State after |
|---|---|
| `done` `{"task":"1"}` | `Done`, attempt 1, no reason |
| `done_manual` `{"task":"1","reason":"by hand"}` | `Done`, attempt 1, no reason |

### Requirement: Change fold
`apply_change(record, &event)` SHALL be a pure function that returns the next
`ChangeRecord` of a change stream: whether the change is regressed, the
archive path once archived, and the reason once rejected. A new record is not
regressed, archived or rejected. `apply(state, &stream, &event)` SHALL return
the next `ChangeState`, which holds the change record and one `TaskState` per
task id: a task stream's event goes to `apply_task` for that task, adding the
task as new when the state lacks it, a change stream's event goes to
`apply_change`, and a validator stream's event leaves the state unchanged. An
event type not in the table below leaves the change record unchanged.
A `ChangeState`'s fields SHALL be private: `record()` and `tasks()` read
them, and a state SHALL come only from `ChangeState::new` and `apply`.

| Event | Next record |
|---|---|
| `regressed` with `task` `change` | regressed |
| `retry` with `target` `change` | not regressed |
| `archived` | archived at `data.archivePath` |
| `rejected` | rejected with `data.reason` |

#### Scenario: Change transitions
- **WHEN** each event below is applied to a new change record
- **THEN** the record after it is as given:

| Event data | Record after |
|---|---|
| `regressed` `{"task":"change","reason":"sync_conflict"}` | regressed |
| `archived` `{"archivePath":"openspec/changes/archive/204-rust-core"}` | archived at `openspec/changes/archive/204-rust-core` |
| `rejected` `{"reason":"wrong idea"}` | rejected with `wrong idea` |
| `synced` `{"defaultBranch":"main","commits":2,"duration":300}` | unchanged |
| `verify_ran` `{"command":"cargo test"}` | unchanged |

#### Scenario: Retry clears a change regression
- **WHEN** `retry` `{"target":"change","reason":"worktree_dirty","attempt":1}` is applied to a regressed change record
- **THEN** the record is not regressed

#### Scenario: Task regressions and retries leave the change record
- **WHEN** each event below is applied to the record before it
- **THEN** the record after it is as given:

| Record before | Event data | Record after |
|---|---|---|
| new | `regressed` `{"task":"1","reason":"scope_regression"}` | not regressed |
| regressed | `retry` `{"target":"1","reason":"verify_red","attempt":2}` | regressed |

#### Scenario: Events reach their stream's state
- **WHEN** a change state with tasks `1` and `2` applies `started` `{"attempt":1}` from the task `2` stream, then `regressed` `{"task":"change"}` from the change stream, then `validator_ran` from the validator stream
- **THEN** task `1` is `Pending`, task `2` is `Running` with attempt 1, and the change record is regressed

#### Scenario: An unknown task stream adds its task
- **WHEN** a change state with task `1` applies `started` `{"attempt":1}` from the task `3` stream
- **THEN** the state holds tasks `1` and `3`, and task `3` is `Running` with attempt 1

#### Scenario: Folded state reads back
- **WHEN** `ChangeState::new([1])` applies `started` `{"attempt":1}` from the task `1` stream, then `archived` `{"archivePath":"openspec/changes/archive/204-rust-core"}` from the change stream
- **THEN** `tasks()` holds only task `1`, `Running` with attempt 1, and `record()` is archived at `openspec/changes/archive/204-rust-core`, not regressed and not rejected

### Requirement: Fold determinism
Folding the same events in the same order SHALL always give equal states, and
folding a sequence SHALL equal folding its second part onto the fold of its
first part. Applying any event to any state SHALL never panic.

#### Scenario: Any event sequence folds the same way
- **WHEN** a property test folds random sequences of up to 50 events, each one the line of a row of "Every event type parses" applied from a random stream, split at a random point
- **THEN** folding a sequence twice gives equal states, folding the whole sequence equals folding the second part onto the fold of the first part, and no fold panics

### Requirement: Change status
`change_status(approved, &state)` SHALL return the first `ChangeStatus` below
whose condition holds:

| Status | Condition |
|---|---|
| `Rejected` | the change record is rejected |
| `Archived` | the change record is archived |
| `Unapproved` | `approved` is false |
| `Regressed` | the change record is regressed, or some task is `Regressed` |
| `Dead` | some task is `Dead` |
| `Running` | some task is `Running` |
| `Done` | every task is `Done`, including when there are none |
| `Pending` | otherwise |

#### Scenario: Status of a change
- **WHEN** the status is derived for each row below
- **THEN** it is the row's status:

| Approved | Change record | Task statuses | Status |
|---|---|---|---|
| false | new | `Pending` | `Unapproved` |
| false | rejected | `Pending` | `Rejected` |
| true | archived | `Done`, `Done` | `Archived` |
| true | regressed | `Done` | `Regressed` |
| true | new | `Done`, `Regressed` | `Regressed` |
| true | new | `Dead`, `Running` | `Dead` |
| true | new | `Running`, `Pending` | `Running` |
| true | new | `Done`, `Done` | `Done` |
| true | new | none | `Done` |
| true | new | `Done`, `Pending` | `Pending` |

### Requirement: Approval seal
`Seal::parse` SHALL read the text of a `.run/approved` marker, with
surrounding whitespace trimmed, as a `Seal` when it is `sha256:` followed by
exactly 64 lowercase hexadecimal digits, and SHALL refuse anything else with a
`SealError`. A `Seal` SHALL give back its text without the whitespace, and
SHALL display as that text. A `SealError` SHALL display as
``not a seal: expected `sha256:` and 64 lowercase hex digits``.

#### Scenario: Seal texts
- **WHEN** each text below is parsed as a seal
- **THEN** the result is as given:

| Text | Result |
|---|---|
| `sha256:` followed by 64 `a` | a seal with that text |
| `sha256:` followed by 64 `a`, then a newline | a seal with the text without the newline |
| `sha256:` followed by 64 `A` | `SealError` |
| `sha256:` followed by 63 `a` | `SealError` |
| `md5:` followed by 64 `a` | `SealError` |
| empty | `SealError` |

#### Scenario: Seal and seal error text
- **WHEN** the seal parsed from `sha256:` followed by 64 `a` and a newline is displayed, and the `SealError` of the text `md5:` followed by 64 `a` is displayed
- **THEN** the seal's text is `sha256:` followed by 64 `a`, and the error's text is ``not a seal: expected `sha256:` and 64 lowercase hex digits``

### Requirement: Change typestate
A change SHALL be a `Change<S>` whose state type `S` is `Draft`, `Approved` or
`Archived`, holding its id and its task ids. `Change::draft(id, tasks)` SHALL
be the only public constructor. `Change<Draft>::approve(recorded, computed)`
SHALL be the only way to get a `Change<Approved>`, and
`Change<Approved>::archive(&state)` the only way to get a `Change<Archived>`.
`approve` SHALL take `recorded` as a `Seal` and `computed` as a
`ComputedSeal`, which only `compute_seal` creates, so approving without
hashing does not compile. `next_task` and `archive` SHALL exist only on
`Change<Approved>`, so code that calls them on a draft, or builds an approved
or archived change by hand, does not compile.

- `approve` SHALL return the approved change holding the seal when `recorded`
  equals the computed seal, and `ApproveError::SealMismatch` with the
  recorded seal and the computed seal as a `Seal` otherwise.
- `next_task(&state)` SHALL return the lowest pending task id in `TaskId`
  order when `change_status(true, &state)` is `Pending`, and none otherwise.
- `archive(&state)` SHALL return the archived change when
  `change_status(true, &state)` is `Done`, and `ArchiveError::NotDone` with
  that status otherwise.
- `id` and `tasks` SHALL give back the id and the task ids the draft was
  built with, in every state.

#### Scenario: Approve checks the seal
- **WHEN** a draft change is approved with each recorded seal below, and as the computed seal `compute_seal` of the one entry `proposal.md`: `a\n`, which is `sha256:0dde7716d600b92d32148bafc60a3111581ee9c4836ae6925c584dcaac2ab9bd`
- **THEN** the result is as given:

| Recorded | Result |
|---|---|
| `sha256:0dde7716d600b92d32148bafc60a3111581ee9c4836ae6925c584dcaac2ab9bd` | `Change<Approved>` holding that seal |
| `sha256:` followed by 64 `a` | `SealMismatch` with the recorded seal and `sha256:0dde7716d600b92d32148bafc60a3111581ee9c4836ae6925c584dcaac2ab9bd` |

#### Scenario: Next task of an approved change
- **WHEN** the next task is asked of an approved change with tasks `10`, `2` and `1` in each state below
- **THEN** it is as given:

| Change record | Tasks | Next task |
|---|---|---|
| new | all `Pending` | `1` |
| new | `1` `Done`, `2` and `10` `Pending` | `2` |
| new | `1` `Running`, `2` and `10` `Pending` | none |
| new | `1` `Dead`, `2` and `10` `Pending` | none |
| new | all `Done` | none |
| regressed | all `Pending` | none |

#### Scenario: Archive needs a done change
- **WHEN** an approved change with tasks `1` and `2` is archived in each state below
- **THEN** the result is as given:

| Change record | Tasks | Result |
|---|---|---|
| new | both `Done` | `Change<Archived>` |
| new | `1` `Done`, `2` `Pending` | `NotDone` with `Pending` |
| regressed | both `Done` | `NotDone` with `Regressed` |

#### Scenario: Gates cannot be skipped
- **WHEN** code outside the crate builds a `Change<Approved>` or a `Change<Archived>` without `approve` or `archive`, calls `next_task` or `archive` on a `Change<Draft>`, passes a `Seal` as the computed seal of `approve`, builds a `ComputedSeal` by hand, builds a `ChangeState` by hand, or writes a `ChangeState`'s record or tasks
- **THEN** it does not compile

#### Scenario: A change keeps its id and tasks
- **WHEN** `Change::draft("204-rust-core", [1, 2])` is read as a draft, then approved with the seal `compute_seal` gives for its entries as both the recorded and the computed seal and read, then archived with both tasks `Done` and read
- **THEN** each time `id` is `204-rust-core` and `tasks` is `1`, `2`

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
the linter kernel's state name corpus test. ADR 035 SHALL also name the
storage kernel's tests of the database, the import, the backups, the owner and
the commit notes, the vcs kernel's test of state outside git and the export
feature's import test. ADR 034 SHALL also name the core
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
| 035 | `035-rust-state-database.md` | `tests/rust-adrs.test.ts`, `crates/kernel/linter/tests/state_names_corpus.rs`, `crates/kernel/storage/tests/state_database.rs`, `crates/kernel/storage/tests/state_import.rs`, `crates/kernel/storage/tests/state_backup.rs`, `crates/kernel/storage/tests/state_owner.rs`, `crates/kernel/storage/tests/committed_records.rs`, `crates/kernel/vcs/tests/state_outside_git.rs`, `crates/features/export/tests/import_feature.rs` |

#### Scenario: Rules block without the Rust ADRs
- **WHEN** `renderRulesBlock` renders osq's own decisions
- **THEN** no line ends in `ADR 022`, `ADR 023`, `ADR 024`, `ADR 025`, `ADR 026`, `ADR 027`, `ADR 028`, `ADR 029`, `ADR 030`, `ADR 031`, `ADR 032`, `ADR 033`, `ADR 034` or `ADR 035`, and `checkProjectRules` reports nothing

#### Scenario: Rust ADR check files exist
- **WHEN** every check file named by ADRs 022 to 035 is looked up from the repository root
- **THEN** each one exists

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

### Requirement: Seal computation
`compute_seal` SHALL give, without IO, the seal that `hashChangeFolder`
gives for a folder holding exactly the given entries of relative path and
bytes, as a `ComputedSeal`. Content SHALL be decoded as JavaScript decodes UTF-8, with CRLF turned
into LF and, in `tasks.md` alone, checkboxes reset as `normalizeTasksMd` does.
Entries SHALL be ordered by path in UTF-16 code unit order. `compute_seal`
SHALL be the only way to get a `ComputedSeal`, whose `as_str` gives the
seal's text and whose `seal` gives it as a `Seal`.

#### Scenario: Seals of entries
- **WHEN** `compute_seal` runs on the entries of each row below, written as `path`: content
- **THEN** the seal is as given:

| Entries | Seal |
|---|---|
| none | `sha256:e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| `proposal.md`: `a\n` | `sha256:0dde7716d600b92d32148bafc60a3111581ee9c4836ae6925c584dcaac2ab9bd` |
| `a.md`: `x\r\ny\r\n` | `sha256:84e73026f37063934c900dfa2c1ecf3f8fdebffc3b1483d78a2275a21b248241` |
| `a.md`: `x\ny\n` | `sha256:84e73026f37063934c900dfa2c1ecf3f8fdebffc3b1483d78a2275a21b248241` |
| `tasks.md`: `- [x] 1. a\n  - [X] 2. b\n` | `sha256:c66367cc16aa800f014845d20689fc87356ebee7053a9dfd46653693529a011a` |
| `tasks.md`: `- [ ] 1. a\n  - [ ] 2. b\n` | `sha256:c66367cc16aa800f014845d20689fc87356ebee7053a9dfd46653693529a011a` |
| `notes/tasks.md`: `- [x] 1. a\n` | `sha256:fa65172b5ab5cee5da25838e4c968ded29d7a4837aa65283758225af2586088f` |
| `tasks.md`: U+00A0 then `- [x] a\n` | `sha256:ba2854b7aadd6685d64d1624f7b144e4b5e5d69e017060244b846491ef0b304b` |
| `tasks.md`: U+0085 then `- [x] a\n` | `sha256:52902fea6a1daefdb3316706390ca2fc5a816709f0eb28a514aacc0a31f007d0` |
| `b.bin`: the bytes `FF FE 41` | `sha256:f2859d36ed56daac01133dde3da6a05522a65da80d2fe1659fd1cf64716c8ac8` |

#### Scenario: JavaScript path order
- **WHEN** `compute_seal` runs on `a-｡.md` (U+FF61): `2\n` and `a-😀.md` (U+1F600): `1\n`, given in that order and again in the reverse order
- **THEN** both seals are `sha256:f47bbfc7ba5286ec24f4ddf82d9bf58771d785ef0b0806c45b8e4ca2ff469938`, the seal of UTF-16 order, and neither is `sha256:e5c08cd78230313694389dde3ad3ff879ccbdf90e1e3c5b738ea76dcf9328e79`, the seal of byte order

#### Scenario: Computed seal reads back
- **WHEN** `compute_seal` runs on the one entry `proposal.md`: `a\n`
- **THEN** its `as_str` is `sha256:0dde7716d600b92d32148bafc60a3111581ee9c4836ae6925c584dcaac2ab9bd`, and its `seal` equals `Seal::parse` of that text

### Requirement: Pinned Rust toolchain
`rust-toolchain.toml` SHALL pin Rust `1.99.1` with the `clippy` and
`rustfmt` components, so a run by hand, the watcher's verify and CI lint
with the same clippy. Every job of `.github/workflows/rust.yml` SHALL
install it with `rustup toolchain install`, which reads the file, before
any step that uses cargo, and SHALL name no Rust version itself. A newer
Rust is a change that edits this requirement and fixes what clippy raises.

#### Scenario: Rust toolchain is pinned once
- **WHEN** `rust-toolchain.toml` and `.github/workflows/rust.yml` are read
- **THEN** they hold each fact below:

| Part | Fact |
|---|---|
| `rust-toolchain.toml` | its `[toolchain]` table sets `channel = "1.99.1"` |
| `rust-toolchain.toml` | its `components` list holds `clippy` and `rustfmt` |
| `jobs.cargo`, `jobs.mutants` and `jobs.parity` | each has one step whose `run` is exactly `rustup toolchain install` |
| `jobs.cargo`, `jobs.mutants` and `jobs.parity` | that step comes before the `Swatinem/rust-cache@` step and before every step whose `run` holds `cargo` or `sh scripts/` |
| every job | no step uses `dtolnay/rust-toolchain@`, and no step has a `toolchain` key under `with` |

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

### Requirement: Link graph
`osq-core` SHALL hold ADR 024's link graph as plain data, with no IO, in
its `graph` module. A `NodeId` is one of `Adr`, `Capability`, `Group`,
`Requirement`, `Scenario`, `File`, `Item`, `Test` and `Change`, in that
order, each holding one text key, and node ids order by that variant
order and then by the key's bytes. An id displays as its kind's prefix, a
colon and its key. A `Location` holds a `file` and an optional 1-based
`line`, and displays as `<file>:<line>`, or as `<file>` without a line. A
`Node` holds its `id`, its `name`, an optional `location`, an optional
`status`, which an ADR node sets to the ADR's status, `public`, which
an item node sets when the item is public, and `function`, which an item
or test node sets when the item is a function. An `EdgeKind` is one of
`applies_to`, `governs`, `owns`, `implements`, `covers`, `reads`,
`writes`, `supersedes` and `departs`, and `as_str` gives that name. An
`Edge` holds its `kind`, its `from` and `to` ids and an optional
`location`, the place in the files that states it.

A `Graph` starts empty. `add_node` adds a node and returns true, or, when
a node with that id is already there, keeps the first node and returns
false. `add_edge` keeps every edge in the order it was added, even when
an end names no node or the same edge was added before. `node` finds a
node by id, `nodes` lists the nodes in id order, `edges` lists every edge
in added order, and `edges_of`, `edges_from` and `edges_to` list, in
added order, the edges of one kind, from one id and to one id. `dangling`
lists, in added order, every edge whose `from` or `to` names no node, so a
rule can report a tag that names something missing.

#### Scenario: Node id display
- **WHEN** each node id below is displayed
- **THEN** it reads as given, and the ids sort in the order of the table:

| Id | Display |
|---|---|
| `Adr("024")` | `adr:024` |
| `Capability("rust-core")` | `capability:rust-core` |
| `Group("rust")` | `group:rust` |
| `Requirement("rust-core/link-graph")` | `requirement:rust-core/link-graph` |
| `Scenario("rust-core/node-id-display")` | `scenario:rust-core/node-id-display` |
| `File("crates/core/src/lib.rs")` | `file:crates/core/src/lib.rs` |
| `Item("crates/core/src/seal.rs::compute_seal")` | `item:crates/core/src/seal.rs::compute_seal` |
| `Test("crates/core/tests/fold.rs::folds")` | `test:crates/core/tests/fold.rs::folds` |
| `Change("231")` | `change:231` |

#### Scenario: Edge kind names
- **WHEN** `as_str` is read for each edge kind
- **THEN** the kinds give, in order, `applies_to`, `governs`, `owns`, `implements`, `covers`, `reads`, `writes`, `supersedes` and `departs`

#### Scenario: Location display
- **WHEN** each location below is displayed
- **THEN** it reads as given:

| File | Line | Display |
|---|---|---|
| `src/lib.rs` | 3 | `src/lib.rs:3` |
| `decisions/001-a.md` | none | `decisions/001-a.md` |

#### Scenario: Graph queries
- **WHEN** an empty graph gets the nodes `capability:a` named `a`, `item:src/lib.rs::f` named `f` and `requirement:a/one` named `One`, then a second node `capability:a` named `other`, then these edges in order: implements `item:src/lib.rs::f` to `requirement:a/one` at `src/lib.rs:3`, implements `item:src/lib.rs::f` to `requirement:a/two` at `src/lib.rs:4`, owns `capability:a` to `file:src/lib.rs`, and implements `item:src/lib.rs::f` to `requirement:a/one` at `src/lib.rs:3` again
- **THEN** the first three `add_node` calls return true and the fourth returns false, `node` of `capability:a` is named `a`, `node` of `file:src/lib.rs` is none, and the queries give:

| Query | Result |
|---|---|
| `nodes` | `capability:a`, `requirement:a/one`, `item:src/lib.rs::f` |
| `edges` | the four edges, in added order |
| `edges_of(implements)` | edges 1, 2 and 4 |
| `edges_of(owns)` | edge 3 |
| `edges_of(covers)` | none |
| `edges_from(item:src/lib.rs::f)` | edges 1, 2 and 4 |
| `edges_to(requirement:a/one)` | edges 1 and 4 |
| `edges_to(capability:a)` | none |
| `dangling` | edges 2 and 3 |

### Requirement: Tag ids
`tag_id(name)` SHALL turn a requirement or scenario name into the kebab-case
id that `Implements:` and `Covers:` tags name: ASCII letters are lowercased,
ASCII digits are kept, every run of any other characters becomes one `-`,
and a leading or trailing `-` is dropped.

#### Scenario: Tag id cases
- **WHEN** `tag_id` reads each name below
- **THEN** it returns the given id:

| Name | Id |
|---|---|
| `Code ownership` | `code-ownership` |
| `ADR records` | `adr-records` |
| `Core does no IO` | `core-does-no-io` |
| `Event lines round-trip` | `event-lines-round-trip` |
| `Rust CI parity job` | `rust-ci-parity-job` |
| `  Spaced -- out!  ` | `spaced-out` |
| `Café menu 2` | `caf-menu-2` |
| `already-kebab` | `already-kebab` |
| empty | empty |

### Requirement: Link rules
A link rule SHALL implement core's `Rule` trait: `name` gives the rule's
name, and `check` reads a `Graph` and returns its findings. A `Finding`
holds the `rule` name, the `node` it is about, an optional `location`,
a `message` and a `fix`, and displays as `<location>: <message>`, or as
`<node>: <message>` without a location. `run_rules(graph, rules)` SHALL
return every rule's findings, rule by rule in the order given, each
rule's findings in the order it returned them.

#### Scenario: Rules run in order
- **WHEN** `run_rules` runs, over the graph of "Graph queries", a rule named `dangling` that returns one finding per dangling edge, about its `from` node, at its location, with the message `<kind> edge to <to> names no node` and the fix `Name a node that exists.`, and then a rule named `quiet` that returns none
- **THEN** it returns these findings, in order:

| Rule | Node | Display |
|---|---|---|
| `dangling` | `item:src/lib.rs::f` | `src/lib.rs:4: implements edge to requirement:a/two names no node` |
| `dangling` | `capability:a` | `capability:a: owns edge to file:src/lib.rs names no node` |

#### Scenario: Finding display
- **WHEN** a finding with the message `m` is displayed with each location below
- **THEN** it reads as given:

| Node | Location | Display |
|---|---|---|
| `adr:001` | `decisions/001-a.md`, no line | `decisions/001-a.md: m` |
| `adr:001` | `src/lib.rs`, line 7 | `src/lib.rs:7: m` |
| `adr:001` | none | `adr:001: m` |

### Requirement: Lock units
`osq-core` SHALL map each file path of an approved task scope to the lock
unit it holds, in its `schedule` module, with no IO. `lock_unit(path)` SHALL
return `crates/core` for a path that starts with `crates/core/`,
`crates/kernel/<name>` for a path that starts with `crates/kernel/<name>/`,
and the path itself for any other path. Paths are compared as given. Two
changes overlap when the lock units of their files share at least one unit.

#### Scenario: Lock unit of a path
- **WHEN** `lock_unit` reads the path in the row
- **THEN** it returns the row's unit:

| Path | Unit |
|---|---|
| `src/a.ts` | `src/a.ts` |
| `crates/core/src/lib.rs` | `crates/core` |
| `crates/core/Cargo.toml` | `crates/core` |
| `crates/kernel/specs/src/lib.rs` | `crates/kernel/specs` |
| `crates/kernel/specs/tests/parse.rs` | `crates/kernel/specs` |
| `crates/kernel/README.md` | `crates/kernel/README.md` |
| `crates/features/run/src/lib.rs` | `crates/features/run/src/lib.rs` |
| `crates/corex/a.rs` | `crates/corex/a.rs` |

### Requirement: Change scheduling
`schedule(queue, running)` in `osq-core`'s `schedule` module SHALL decide,
with no IO, which approved changes may start now, as ADR 027 says. Each
`QueuedChange` holds its `id`, whether it is `approved`, its `dependencies`,
each a `Dependency` with an `id` and whether it is `done`, and the `files` of
its approved task scopes. Each `RunningChange` holds its `id` and `files`.
The result SHALL be a `Schedule` holding `states`, one `ScheduledChange` with
the change's `id` and `ScheduleState` per queued change in queue order, and
`start`, the ids of the `Ready` changes in queue order. A queued change whose
id names a running change SHALL be left out of both, and each state SHALL
follow "Schedule states".

#### Scenario: Scheduling is deterministic
- **WHEN** `schedule` runs twice on any queue and running set
- **THEN** both results are equal

#### Scenario: Started and running changes never overlap
- **WHEN** `schedule` runs on any queue and running set
- **THEN** no two of the started and running changes share a lock unit, except running changes with each other

#### Scenario: An unmet dependency never starts
- **WHEN** `schedule` runs on any queue and running set
- **THEN** no started change is unapproved or has a dependency that is not done

### Requirement: Schedule states
A queued change's state in `schedule`'s result SHALL be the first of these
that holds:

1. `NeedsApproval` when it is not approved.
2. `WaitingOn` the first of its dependencies, in their order, that is not done.
3. `BlockedBy` the first running change, in running order, that it overlaps.
4. `BlockedBy` the first change before it in the queue that this call made `Ready` and that it overlaps.
5. `Ready`.

A `BlockedBy` state SHALL hold the other change's id and the lock units the
two share, in byte order. A state SHALL display as its reason: `ready`,
`needs approval`, `waiting on <id>`, or `blocked by <id>: ` followed by the
shared units joined by `, `.

#### Scenario: Every state and overlap rule
- **WHEN** `schedule` runs with the running change `300` holding `src/a.ts` and the queue below, in this order
- **THEN** each change has the row's state, displayed as given, and `start` is `204`, `206`:

| Id | Approved | Dependencies | Files | State |
|---|---|---|---|---|
| `201` | no | none | `src/x.ts` | `needs approval` |
| `202` | yes | `150` done, `151` not done, `152` not done | `src/y.ts` | `waiting on 151` |
| `203` | yes | `150` done | `src/a.ts`, `src/b.ts` | `blocked by 300: src/a.ts` |
| `204` | yes | none | `crates/kernel/specs/src/lib.rs` | `ready` |
| `205` | yes | none | `crates/kernel/specs/tests/parse.rs` | `blocked by 204: crates/kernel/specs` |
| `206` | yes | none | `crates/core/src/lib.rs`, `src/b.ts` | `ready` |
| `207` | yes | none | `crates/core/Cargo.toml`, `src/b.ts` | `blocked by 206: crates/core, src/b.ts` |
| `300` | yes | none | `src/z.ts` | left out |

#### Scenario: Running changes come first
- **WHEN** `schedule` runs with the running changes `300` holding `src/a.ts` and `301` holding `src/b.ts`, and one queued approved change `210` holding `src/b.ts` and `src/a.ts`
- **THEN** `210` is `blocked by 300: src/a.ts` and `start` is empty

### Requirement: Feature trait
`osq-core` SHALL hold, in its `feature` module and with no IO, the object
safe `Feature` trait of ADR 028, which each feature crate implements once.
`name` gives the feature's name; `commands` lists `Command` values, each with
a `name`, `summary` and `usage`; `run` takes an `Invocation` of the project
`root`, the `command` and its string `args`, and returns an `Output` with the
`text` to print or a `FeatureError`. As ADR 030 says, `reacts_to` lists the
`EventKind` values the feature reacts to, an empty list by default, and
`react` takes a `&Reaction<'_>` and returns an `Output` or a
`FeatureError`, by default `Output::text("")`.

#### Scenario: A hand-written feature runs its commands
- **WHEN** a test implements `Feature` as `echo`, offering `say` with usage `<words>...` and `fail` with an empty usage, and runs the invocation in the row
- **THEN** `run` returns the row's result:

| Command | Args | Result |
|---|---|---|
| `say` | `a`, `b` | output `a b` |
| `say` | none | `Usage` error displayed `usage of say: needs words` |
| `fail` | none | `Failed` error displayed `fail failed: it always fails` |
| `nope` | none | `UnknownCommand` error displayed `unknown command: nope` |

#### Scenario: Features register as a list
- **WHEN** the `echo` feature and a second test feature `count`, offering `count`, are held in that order as a `Vec<Box<dyn Feature>>`
- **THEN** their names read `echo`, `count`, the command names read `say`, `fail`, `count`, and the invocation `count` with args `x`, `y` sent to the first feature that lists `count` returns output `2`

#### Scenario: Reaction defaults
- **WHEN** a test feature implements only `name`, `commands` and `run`, and its `reacts_to` and its `react` with a `Reaction` of a `rejected` envelope are called
- **THEN** `reacts_to` is empty and `react` returns `Output::text("")`

### Requirement: Feature constructors
`Command`, `Invocation`, `Output`, `FeatureError` and each `FeatureError`
variant SHALL be `#[non_exhaustive]`, so a field or variant added later
touches no feature crate. Code outside `osq-core` SHALL build them through
`Command::new(name, summary, usage)` and the `Command` builders of "Command
reference data", `Invocation::new(root, command, args)`,
`Output::text(text)`, `Output::with_code(text, code)`,
`FeatureError::unknown_command(name)`,
`FeatureError::usage(command, message)` and
`FeatureError::failed(command, message)`, and SHALL read their public fields.
`Output` holds the `text` to print and the `code: i32` the process exits
with: `Output::text` gives the code 0, and `Output::with_code` the code it
is given, for a command that prints its text on stdout and still fails,
as a JSON document of findings does.

#### Scenario: Constructors fill every field
- **WHEN** the constructor call in the row runs in a test outside `osq-core`
- **THEN** the value's public fields hold the row's values:

| Call | Fields |
|---|---|
| `Command::new("say", "Says words", "<words>...")` | `name` `say`, `summary` `Says words`, `usage` `<words>...` |
| `Invocation::new("/p", "say", ["a", "b"])` | `root` `/p`, `command` `say`, `args` `a`, `b` |
| `Output::text("a b")` | `text` `a b` |
| `FeatureError::unknown_command("nope")` | `UnknownCommand` with name `nope` |
| `FeatureError::usage("say", "needs words")` | `Usage` with `command` `say`, `message` `needs words` |
| `FeatureError::failed("fail", "it always fails")` | `Failed` with `command` `fail`, `message` `it always fails` |

#### Scenario: Output exit codes
- **WHEN** the `Output` constructor call in the row runs in a test outside `osq-core`
- **THEN** the output's `text` and `code` hold the row's values:

| Call | `text` | `code` |
|---|---|---|
| `Output::text("a b")` | `a b` | 0 |
| `Output::with_code("bad", 1)` | `bad` | 1 |
| `Output::with_code("odd", 3)` | `odd` | 3 |

### Requirement: Feature errors
A `FeatureError` SHALL be `UnknownCommand` with the command name, `Usage` with
the command and a message for arguments the feature cannot read, or `Failed`
with the command and a message for a command that failed after reading its
arguments. It SHALL implement `std::error::Error` and display as
`unknown command: <name>`, `usage of <command>: <message>` or
`<command> failed: <message>`.

#### Scenario: Feature error text
- **WHEN** the error in the row is displayed
- **THEN** it reads the row's text:

| Error | Text |
|---|---|
| `FeatureError::unknown_command("nope")` | `unknown command: nope` |
| `FeatureError::usage("say", "needs words")` | `usage of say: needs words` |
| `FeatureError::failed("fail", "it always fails")` | `fail failed: it always fails` |

### Requirement: Scope coverage
`scope_covers_path(scope: &[String], path: &str) -> bool` in `osq-core`
SHALL tell whether scope entries cover one project-relative path, as
TypeScript's `scopeCoversPath` does and rust-specs "Scope globs" spells out:
entry and path normalized (JavaScript-trimmed, `\` to `/`, leading `./`
runs removed), then an exact match or a whole-path match of a pattern entry,
one holding `*` or `?` or ending with `/`. It is the one glob matcher; the
specs kernel's `scope_covers_path` calls it.

#### Scenario: Scope coverage cases
- **WHEN** `osq_core::scope_covers_path` checks each scope and path below
- **THEN** it returns the given result:

| Scope | Path | Covered |
|---|---|---|
| `src/alpha/**` | `src/alpha/a.ts` | true |
| `src/alpha/**` | `src/alpha` | false |
| `src/*.ts` | `src/x/a.ts` | false |
| `src/**/*.ts` | `src/a.ts` | true |
| `src/**.ts` | `src/x/a.ts` | true |
| `src/?.ts` | `src//.ts` | false |
| `src/alpha/` | `src/alpha/deep/a.ts` | true |
| `src\a.ts` | `src/a.ts` | true |
| `␠␠src/a.ts␠␠` | `src/a.ts` | true |
| `src/{a,b}.ts` | `src/a.ts` | false |
| none | `src/a.ts` | false |

`␠` stands for one space.

### Requirement: Scope audit
`audit_scope(audit: &ScopeAudit) -> Vec<Disallowed>` in `osq-core` SHALL
give every changed path a task may not have changed, as TypeScript's
guards do. `ScopeAudit` holds `scope`,
`tests_modify`, `change_folder`, `test_folders`, `lock_rules` and
`changes`, each a `ChangedPath { path, change }` with `change` `Added`,
`Modified` or `Deleted`. Each `Disallowed { path, reason }` has
`OutsideScope`, `FrozenTestModified` or `FrozenTestDeleted`, sorted by
path, `OutsideScope` first.

#### Scenario: Scope audit cases
- **WHEN** `audit_scope` runs with the scope `crates/alpha/**` and `src/a.ts`, the change folder `openspec/changes/001-a`, the test folders `crates/alpha/tests` and `crates/beta/tests`, the lock rules of Rust (manifest `Cargo.toml`, lock file `Cargo.lock`) and TypeScript (manifest `package.json`, lock files `package-lock.json`, `pnpm-lock.yaml` and `yarn.lock`), and the row's changes and `tests_modify`
- **THEN** it returns exactly the row's disallowed paths:

| Changes | `tests_modify` | Disallowed |
|---|---|---|
| `src/a.ts` modified | false | none |
| `src/b.ts` modified | false | `src/b.ts` outside scope |
| `crates/alpha/src/lib.rs` deleted | false | none |
| `crates/alpha/Cargo.toml` modified, `Cargo.lock` modified | false | none |
| `Cargo.lock` modified | false | `Cargo.lock` outside scope |
| `crates/beta/Cargo.toml` modified, `Cargo.lock` modified | false | `Cargo.lock` outside scope, `crates/beta/Cargo.toml` outside scope |
| `crates/alpha/Cargo.toml` modified, `crates/gamma/Cargo.lock` modified | false | `crates/gamma/Cargo.lock` outside scope |
| `crates/alpha/Cargo.toml` modified, `pnpm-lock.yaml` modified | false | `pnpm-lock.yaml` outside scope |
| `crates/alpha/tests/a.rs` modified | false | `crates/alpha/tests/a.rs` frozen test modified |
| `crates/alpha/tests/a.rs` modified | true | none |
| `crates/alpha/tests/a.rs` deleted | false | `crates/alpha/tests/a.rs` frozen test deleted |
| `crates/alpha/tests/new.rs` added | false | none |
| `crates/beta/tests/a.rs` modified | true | `crates/beta/tests/a.rs` outside scope, `crates/beta/tests/a.rs` frozen test modified |
| `crates/beta/tests/new.rs` added | false | `crates/beta/tests/new.rs` outside scope |
| `tests/new.test.ts` added | false | none |
| `tests/old.test.ts` modified | true | `tests/old.test.ts` outside scope, `tests/old.test.ts` frozen test modified |
| `openspec/changes/001-a/.run/results/1.md` added | false | none |
| `openspec/changes/001-a/tasks.md` modified | false | none |
| `openspec/changes/001-ab/notes.md` added | false | `openspec/changes/001-ab/notes.md` outside scope |

### Requirement: Scope audit rules
A changed path SHALL be `OutsideScope` unless it is added under the root
`tests` folder, the scope covers it, it is in the change folder, or it is a
lock file following a covered changed manifest: a `LockRule { manifests,
lock_files }` names both base names and the manifest's folder is at or
below the lock file's. A modified or deleted path at or under `tests` or a
test folder is frozen unless `tests_modify` is set and the scope covers
it.

#### Scenario: Lock file at the root follows any covered manifest
- **WHEN** `audit_scope` runs with the scope `crates/alpha/deep/**`, the Rust lock rule and the changes `crates/alpha/deep/Cargo.toml` and `Cargo.lock`, both modified
- **THEN** it returns no disallowed path

### Requirement: Event kinds
`osq-core` SHALL export `EventKind`, a `#[non_exhaustive]` enum deriving
`Clone`, `Copy`, `Debug`, `PartialEq`, `Eq` and `Hash`, with one unit
variant per `Event` variant, of the same name. `Event::kind(&self) ->
EventKind` SHALL give the variant's kind, and `EventKind::name(self) ->
&'static str` the `type` string that variant's event lines carry.

#### Scenario: Kinds of events
- **WHEN** a test reads `kind()` of the event in the row and `name()` of that kind
- **THEN** they are the row's:

| Event | Kind | Name |
|---|---|---|
| a `rejected` event | `EventKind::Rejected` | `rejected` |
| a `dead` event | `EventKind::Dead` | `dead` |
| a `recertification` event | `EventKind::Recertification` | `recertification` |
| a `verify_ran` event | `EventKind::VerifyRan` | `verify_ran` |

#### Scenario: Every kind names its type
- **WHEN** a test parses one valid line of each event type osq writes with `parse_event_line`, as the event round-trip tests build them
- **THEN** each event's `kind().name()` equals the line's `type`, and the kinds are all different

### Requirement: Reaction
`osq-core` SHALL export `Reaction<'a>`, a `#[non_exhaustive]` struct
deriving `Clone`, `Copy` and `Debug`, holding `root: &'a Path`, the project
root, `change: &'a Path`, the change folder, and `envelope: &'a Envelope`,
the event to react to. Code outside `osq-core` SHALL build it with
`Reaction::new(root, change, envelope)`.

#### Scenario: Reaction fields
- **WHEN** a test outside `osq-core` calls `Reaction::new` with the root `/p`, the change `/p/openspec/changes/001-a` and a `rejected` envelope
- **THEN** its `root`, `change` and `envelope` fields are those values

### Requirement: Change ids
Core SHALL read the change id a human gives a Rust command with
`parse_change_id(input: &str, slug: bool) -> Result<ChangeId, ChangeIdError>`,
doing no IO, and every Rust feature SHALL match a change id only through it.
With `trimmed` the input without the surrounding whitespace `str::trim`
removes, and a name being one or more parts joined by single `-`, each part
one or more ASCII lowercase letters or ASCII digits:

- When `trimmed` is one or more ASCII digits, it is `ChangeId::Number`
  holding `trimmed`. It names a folder whose name starts with one or more
  ASCII digits that equal `trimmed` once leading zeros are removed from both,
  followed by the end of the name or by `-`.
- Otherwise, when `trimmed` is a name and `slug` is false, it is
  `ChangeId::Folder` holding `trimmed`. It names only a folder whose name
  equals `trimmed`.
- Otherwise, when `trimmed` is a name and `slug` is true, it is
  `ChangeId::Slug` holding `trimmed`. It names a folder whose name equals
  `trimmed`, or is one or more ASCII digits followed by `-` and `trimmed`.
- Anything else is a `ChangeIdError` holding the input as given and `slug`.

`ChangeId::names(&self, folder: &str) -> bool` SHALL tell whether the id
names a folder name, as these rules say. `ChangeIdError` SHALL implement
`std::error::Error`, and its display SHALL be
`"<input>" is not a change id; give the change's number, such as 7 or 007, or its full folder name`
when `slug` is false, and
`"<input>" is not a change id; give the change's number, such as 7 or 007, its full folder name, or that name without its number`
when it is true, `<input>` being the input as given.

#### Scenario: Change id names a folder
- **WHEN** a test parses the row's input with the row's `slug` and asks whether the id names the row's folder
- **THEN** the answer is the row's:

| Input | Slug | Folder | Names |
|---|---|---|---|
| `310` | false | `310-rust-land` | yes |
| `0310` | false | `310-rust-land` | yes |
| `  7  ` | false | `007-alpha` | yes |
| `7` | false | `0007` | yes |
| `0` | false | `000-zero` | yes |
| `31` | false | `310-rust-land` | no |
| `310` | false | `3100-other` | no |
| `310` | false | `310x` | no |
| `310` | false | `rust-land` | no |
| `310-rust-land` | false | `310-rust-land` | yes |
| `310-rust` | false | `310-rust-land` | no |
| `310-wrong-slug` | false | `310-rust-land` | no |
| `310x` | false | `310-rust-land` | no |
| `x-y` | false | `x-y` | yes |
| `rust-land` | false | `310-rust-land` | no |
| `rust-land` | true | `310-rust-land` | yes |
| `rust-land` | true | `rust-land` | yes |
| `land` | true | `310-rust-land` | no |
| `rust-land` | true | `x-rust-land` | no |

#### Scenario: Change id refused
- **WHEN** a test parses the row's input with the row's `slug`
- **THEN** it gives a `ChangeIdError` displayed as the row's text, where `<forms>` is `give the change's number, such as 7 or 007, or its full folder name` and `<slug forms>` is `give the change's number, such as 7 or 007, its full folder name, or that name without its number`:

| Input | Slug | Display |
|---|---|---|
| `310]` | false | `"310]" is not a change id; <forms>` |
| `31O` | false | `"31O" is not a change id; <forms>` |
| empty | false | `"" is not a change id; <forms>` |
| `  ` | false | `"  " is not a change id; <forms>` |
| `-2` | false | `"-2" is not a change id; <forms>` |
| `310-` | false | `"310-" is not a change id; <forms>` |
| `310--x` | false | `"310--x" is not a change id; <forms>` |
| `310_x` | false | `"310_x" is not a change id; <forms>` |
| `Rust-Land` | true | `"Rust-Land" is not a change id; <slug forms>` |
| `-2` | true | `"-2" is not a change id; <slug forms>` |
| `rust land` | true | `"rust land" is not a change id; <slug forms>` |

### Requirement: Managed blocks
`osq-core` SHALL hold the one copy of the managed blocks that `osq init`
writes and `osq doctor` checks, in a `managed` module whose items are
exported from the crate root, as TypeScript's `init-blocks.ts`,
`init-managed.ts`, `gitattributes-block.ts`, `rules-block.ts` and
`traceability-block.ts` in `src/core/foundation/` hold them, byte for byte.
Its constants are:

- `AGENTS_BLOCK`, `PLANNER_BLOCK` and `CLAUDE_PLAN_COMMAND`: TypeScript's
  `MANAGED_AGENTS_MD_BODY`, `MANAGED_PLANNER_BLOCK` and
  `MANAGED_CLAUDE_PLAN_COMMAND`, each from `<!-- OSQ:START -->` through
  `<!-- OSQ:END -->`, held as committed text files under the module;
- `GITATTRIBUTES_BLOCK`:
  `# OSQ:GITATTRIBUTES:START\n* text=auto\n# OSQ:GITATTRIBUTES:END`.

Its functions are pure:

- `managed_file(title: &str, block: &str) -> String` gives
  `# <title>\n\n<block>\n`, the text of a managed file that did not exist;
- `replace_managed_block(content: &str, block: &str) -> String` gives
  TypeScript's `replaceManagedBlock`: every well-formed
  `<!-- OSQ:START -->`…`<!-- OSQ:END -->` pair and every stray marker is
  removed, and the first of them is replaced by the block; content with no
  marker gets the block appended after a separator that leaves one empty
  line, and a final newline;
- `apply_gitattributes_block(content: &str) -> Option<String>` gives
  TypeScript's `applyBlock`, or `None` when the first ordered marker pair
  already holds `GITATTRIBUTES_BLOCK`;
- `apply_rules_block(content: &str, block: Option<&str>) -> String` gives
  TypeScript's `applyRulesBlock` for the project rules block, inserted
  directly before `<!-- OSQ:START -->` or appended, and removed with the
  empty line after it when `block` is `None`;
- `traceability_block(file: TraceabilityFile, scope: &str) -> String`, with
  the enum `TraceabilityFile` of `Agents` and `Planner`, gives TypeScript's
  `agentsBlock` or `plannerBlock` for that scope text;
- `apply_traceability_block(content: &str, block: Option<&str>) -> String`
  gives TypeScript's `applyTraceabilityBlock`: the block goes on the line
  after `<!-- OSQ:END -->`, or at the end, and `None` removes it with the
  newline after it.

#### Scenario: Managed block replacement
- **WHEN** `replace_managed_block` runs on the row's content and `AGENTS_BLOCK`, or `managed_file` runs with the title `AGENTS` for the row `none`
- **THEN** it gives the row's text, written with `\n` escapes, where `<agents>` stands for `AGENTS_BLOCK`, `<S>` for `<!-- OSQ:START -->` and `<E>` for `<!-- OSQ:END -->`:

| Content | Text |
|---|---|
| none | `# AGENTS\n\n<agents>\n` |
| `` | `\n\n<agents>\n` |
| `x` | `x\n\n<agents>\n` |
| `x\n` | `x\n\n<agents>\n` |
| `x\n\n` | `x\n\n<agents>\n` |
| `a\n<S>\nold\n<E>\nb` | `a\n<agents>\nb` |
| `<E>\nTop.\n<S>\na\n<S>\nb\n<E>\nTail` | `<agents>\nTop.\n\na\n\nTail` |
| `a <S> b` | `a <agents> b` |

#### Scenario: Gitattributes block
- **WHEN** `apply_gitattributes_block` runs on the row's content
- **THEN** it gives the row's text, written with `\n` escapes, where `<G>` stands for `GITATTRIBUTES_BLOCK`, `<GS>` for `# OSQ:GITATTRIBUTES:START` and `<GE>` for `# OSQ:GITATTRIBUTES:END`:

| Content | Text |
|---|---|
| `` | `<G>\n` |
| `*.png binary\n` | `<G>\n\n*.png binary\n` |
| `<G>\n*.png binary\n` | none |
| `a\n<GS>\nold\n<GE>\nb\n` | `a\n<G>\nb\n` |
| `<GE>\nx\n<GS>\n` | `<G>\n\n<GE>\nx\n<GS>\n` |

#### Scenario: Project rules block
- **WHEN** `apply_rules_block` runs on the row's content and block, where `<rules>` is `<!-- OSQ:RULES:START -->\n## Project rules\n\n- R. ADR 001\n<!-- OSQ:RULES:END -->`, `<RS>` is `<!-- OSQ:RULES:START -->`, `<RE>` is `<!-- OSQ:RULES:END -->`, `<S>` is `<!-- OSQ:START -->` and `<E>` is `<!-- OSQ:END -->`
- **THEN** it gives the row's text, written with `\n` escapes:

| Content | Block | Text |
|---|---|---|
| `` | `<rules>` | `<rules>\n` |
| `x` | `<rules>` | `x\n\n<rules>\n` |
| `x\n` | `<rules>` | `x\n\n<rules>\n` |
| `# A\n\n<S>\nm\n<E>\n` | `<rules>` | `# A\n\n<rules>\n\n<S>\nm\n<E>\n` |
| `# A\n\n<RS>\nold\n<RE>\n\n<S>\nm\n<E>\n` | `<rules>` | `# A\n\n<rules>\n\n<S>\nm\n<E>\n` |
| `<rules>\nkeep` | `<rules>` | `<rules>\nkeep` |
| `# A\n\n<RS>\nold\n<RE>\n\n<S>\nm\n<E>\n` | none | `# A\n\n<S>\nm\n<E>\n` |
| `a\n<RS>\nold\n<RE>\nb` | none | `a\nb` |
| `plain\n` | none | `plain\n` |

#### Scenario: Traceability block texts
- **WHEN** `traceability_block` runs with the row's file and the scope `alpha, beta`
- **THEN** it gives the row's text, written with `\n` escapes:

| File | Text |
|---|---|
| `Planner` | ``<!-- OSQ:TRACEABILITY:START -->\n## Traceability\n\nTraceability covers alpha, beta.\n\n- Under `## Scenarios` in each task, list the scenarios its tests prove as `- <capability>: <scenario name>`, and scope their test files.\n- Give a scenario with more than one case a table of exact inputs and outputs directly under its THEN.\n- Put every test that names a modified scenario in its task's scope with `tests.modify: true`; `osq lint` lists them.\n- Have exported functions tagged with `@scenario` and `@adr`.\n<!-- OSQ:TRACEABILITY:END -->`` |
| `Agents` | ``<!-- OSQ:TRACEABILITY:START -->\n## Traceability\n\nFor alpha, beta:\n\n- Prove each scenario with `import { scenario } from '@matteeh/osq/testing'` and `scenario('<capability>', '<scenario name>', { covers: fn }, ({ run, then, each }) => ...)`, with literal names. Call `fn` only through `run`.\n- Take expected values from the scenario's THEN lines and tables, never from running the code.\n- Check a table with `each`. Check a rule that holds for every input with a property test inside `then`.\n- Tag each exported function you add or change in a doc comment directly above `export function` or `export const <name> = (...) =>`: one `@scenario <capability>: <scenario name>` line per scenario it serves and one `@adr <number>` line per decision it follows.\n<!-- OSQ:TRACEABILITY:END -->`` |

#### Scenario: Traceability block placement
- **WHEN** `apply_traceability_block` runs on the row's content and block, where `<trace>` is `traceability_block(Planner, "alpha")`, `<TS>` is `<!-- OSQ:TRACEABILITY:START -->`, `<TE>` is `<!-- OSQ:TRACEABILITY:END -->`, `<S>` is `<!-- OSQ:START -->` and `<E>` is `<!-- OSQ:END -->`
- **THEN** it gives the row's text, written with `\n` escapes:

| Content | Block | Text |
|---|---|---|
| `x` | `<trace>` | `x\n<trace>\n` |
| `# A\n\n<S>\nm\n<E>\nrest\n` | `<trace>` | `# A\n\n<S>\nm\n<E>\n<trace>\nrest\n` |
| `# A\n<E>rest` | `<trace>` | `# A\n<E>\n<trace>\nrest` |
| `<TS>\nold\n<TE>\nz` | `<trace>` | `z\n<trace>\n` |
| `a\n<TS>\nold\n<TE>\nz` | none | `a\nz` |
| `plain\n` | none | `plain\n` |

### Requirement: Change not found
Core SHALL refuse a change id that names no change with `ChangeNotFound`,
built by `ChangeNotFound::new(input: &str, slug: bool)` from the input as
given and whether a slug was accepted, with no IO. It SHALL implement
`std::error::Error`, and display as `no change matches "<input>"; <forms>`,
`<forms>` being the accepted forms `ChangeIdError` names for the same
`slug` in "Change ids", written once in core.

#### Scenario: Change not found text
- **WHEN** a test builds `ChangeNotFound::new` with the row's input and `slug`
- **THEN** its display is the row's text, where `<forms>` is `give the change's number, such as 7 or 007, or its full folder name` and `<slug forms>` is `give the change's number, such as 7 or 007, its full folder name, or that name without its number`:

| Input | Slug | Display |
|---|---|---|
| `9` | false | `no change matches "9"; <forms>` |
| `  7  ` | false | `no change matches "  7  "; <forms>` |
| `001-alpha-x` | false | `no change matches "001-alpha-x"; <forms>` |
| `alpha` | true | `no change matches "alpha"; <slug forms>` |

### Requirement: Land modes
`osq-core` SHALL hold, with no IO, `LandMode` with the variants `Auto` and
`Manual`, exported from the crate root and deriving `Debug`, `Clone`,
`Copy`, `PartialEq` and `Eq`, as ADR 031 section 5 names them. `as_str`
gives `auto` or `manual`, and `LandMode::parse(text: &str) ->
Option<LandMode>` gives the mode whose `as_str` equals the text and `None`
for any other text, case and whitespace included.

#### Scenario: Land mode text
- **WHEN** `LandMode::parse` reads each text below
- **THEN** it gives the row's result, and `as_str` of each mode it gives is the text

| Text | Result |
|---|---|
| `auto` | `Some(LandMode::Auto)` |
| `manual` | `Some(LandMode::Manual)` |
| `Manual` | `None` |
| ` auto` | `None` |
| empty | `None` |

### Requirement: Command reference data
A `Command` SHALL also hold its `group: CommandGroup`, its `arguments:
Vec<CommandArgument>` and its `options: Vec<CommandOption>`, which the CLI
reference prints. `Command::new` gives `CommandGroup::Other` and no
arguments or options, so a feature that sets none still builds. Three
builders take the command and return it changed: `in_group(group)` sets the
group, `with_argument(name, description)` appends a `CommandArgument { name,
description }`, and `with_option(term, description)` appends a
`CommandOption { term, description }`, each in call order. A `name` is the
argument as the usage writes it, such as `<id>` or `[paths...]`, and a
`term` the option with its short form and value, such as `-p, --print` or
`--brief <file>`.

`CommandGroup` is `Everyday`, `SetupAndRunning`, `Inspection`, `Plumbing`
or `Other`, in that order, and `title()` gives `Everyday`, `Setup and
running`, `Inspection`, `Plumbing` and `Other`, the titles of TypeScript's
`COMMAND_GROUPS` and the docs page's last section. `CommandArgument`,
`CommandOption` and `CommandGroup` derive `Clone`, `Debug`, `PartialEq` and
`Eq`, `CommandGroup` also `Copy`, the two structs are `#[non_exhaustive]`
with public fields, and all three are exported from the crate root.

#### Scenario: Command builders
- **WHEN** a test outside `osq-core` builds `Command::new("say", "Says words", "<words>... [--loud]").in_group(CommandGroup::Inspection).with_argument("<words>...", "the words to say").with_option("--loud", "say them loudly").with_option("-q, --quiet", "say them softly")`
- **THEN** its `group` is `Inspection`, its `arguments` hold one argument `<words>...` with the description `the words to say`, and its `options` hold `--loud` and then `-q, --quiet` with their descriptions

#### Scenario: Command without reference data
- **WHEN** a test builds `Command::new("say", "Says words", "<words>...")`
- **THEN** its `group` is `Other` and its `arguments` and `options` are empty

#### Scenario: Group titles
- **WHEN** a test reads `title()` of each `CommandGroup` in order
- **THEN** it gives `Everyday`, `Setup and running`, `Inspection`, `Plumbing` and `Other`

### Requirement: Stderr lines
`Output` SHALL hold `stderr: Vec<String>`, the lines a command prints on
stderr, each without its line break; `Output::text` and `Output::with_code`
SHALL give it empty. `Output::with_stderr(self, lines)` SHALL return the
output with `stderr` set to `lines` and every other field kept.
`FeatureError::with_stderr(self, lines)` SHALL return a `Failed` error that
keeps those lines and is otherwise equal, and SHALL return any other error
unchanged. `FeatureError::stderr(&self) -> &[String]` SHALL give a `Failed`
error's kept lines, and an empty slice for every other error and for a
`Failed` error built without them. A `FeatureError`'s display SHALL not
change.

#### Scenario: Stderr lines on output and errors
- **WHEN** the call in the row runs in a test outside `osq-core`
- **THEN** the value's stderr lines and display are the row's:

| Call | Stderr lines | Display |
|---|---|---|
| `Output::text("a")` | none | not shown |
| `Output::with_code("a", 1).with_stderr(["one", "two"])` | `one`, `two`, with `text` `a` and `code` 1 | not shown |
| `FeatureError::failed("sync", "stopped")` | none | `sync failed: stopped` |
| `FeatureError::failed("sync", "stopped").with_stderr(["main has 1 new commit"])` | `main has 1 new commit` | `sync failed: stopped` |
| `FeatureError::usage("sync", "needs an id").with_stderr(["x"])` | none | `usage of sync: needs an id` |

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

### Requirement: Workspace lint table
The root `Cargo.toml`'s `[workspace.lints]` tables SHALL set every lint
level below, so `unwrap`, a bare `#[allow]`, a debug macro, a placeholder, a
print or `+` on strings fails clippy. `clippy.toml` SHALL set the settings
below. `allow-unwrap-in-tests` allows `unwrap` inside `#[test]` functions
only; helpers and `src/` use `expect` with a reason.

#### Scenario: Workspace lint levels
- **WHEN** the root `Cargo.toml` is read
- **THEN** its `[workspace.lints]` tables set each lint to the level given:

| Table | Lint | Level |
|---|---|---|
| `[workspace.lints.rust]` | `missing_docs` | `"deny"` |
| `[workspace.lints.rust]` | `unsafe_code` | `"forbid"` |
| `[workspace.lints.clippy]` | `pedantic` | `{ level = "warn", priority = -1 }` |
| `[workspace.lints.clippy]` | `missing_docs_in_private_items` | `"deny"` |
| `[workspace.lints.clippy]` | `too_many_lines` | `"deny"` |
| `[workspace.lints.clippy]` | `unwrap_used` | `"deny"` |
| `[workspace.lints.clippy]` | `allow_attributes_without_reason` | `"deny"` |
| `[workspace.lints.clippy]` | `dbg_macro` | `"deny"` |
| `[workspace.lints.clippy]` | `todo` | `"deny"` |
| `[workspace.lints.clippy]` | `unimplemented` | `"deny"` |
| `[workspace.lints.clippy]` | `print_stdout` | `"deny"` |
| `[workspace.lints.clippy]` | `print_stderr` | `"deny"` |
| `[workspace.lints.clippy]` | `string_add` | `"deny"` |

#### Scenario: Clippy settings
- **WHEN** `clippy.toml` is read
- **THEN** it sets each key to the value given:

| Key | Value |
|---|---|
| `too-many-lines-threshold` | `80` |
| `allow-unwrap-in-tests` | `true` |

### Requirement: Verify script rustdoc check
`scripts/verify-rust.sh` SHALL build the workspace's docs with
`cargo doc --workspace --no-deps --locked` and `RUSTDOCFLAGS` set to `-D warnings`,
after clippy and before the tests, so a broken intra-doc link, a redundant
link target or a public doc that links a private item fails the verify.
Clippy does not run rustdoc, so without this step those docs pass.

#### Scenario: Verify script denies rustdoc warnings
- **WHEN** `sh scripts/verify-rust.sh` runs with no `OSQ_DIFF` and a `cargo` on `PATH` that prints `cargo 1.99.1 (stub)` for `--version`, prints `cargo-nextest 0.9.152 (stub)` for `nextest --version` without recording it, records its other arguments, and records the value of `RUSTDOCFLAGS` it was given when its first argument is `doc`
- **THEN** the script exits 0, records `doc --workspace --no-deps --locked` once, as the third recorded command, and the recorded `RUSTDOCFLAGS` is `-D warnings`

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

### Requirement: Stack cut rule
`osq-core` SHALL decide what a stacked approval does next as TypeScript's
`decideStackCut` does, with no IO. These items SHALL be public and exported
from the crate root, each deriving `Debug`, `Clone`, `PartialEq` and `Eq`:

- `StackedOnLine`, holding `folder: String`, `hash: String` and `overlap: Option<Vec<String>>`, the shared capabilities of an overlap line.
- `DependencyState`, an enum: `Landed`, `Approved(String)` and `Archived(String)`, each holding the approved hash, and `Unapproved`.
- `StackCut`, an enum: `Wait`, `Halt { reason: RegressionReason, detail: String }` and `Cut { base: String }`.

`parse_stacked_on(text: &str) -> Vec<StackedOnLine>` SHALL read a
`.run/stacked-on` file as TypeScript's `parseStackedOn` does: each line,
trimmed and split on runs of whitespace, gives a line when it has at least
two words, the folder and the hash; it is an overlap line when its third
word is `overlap` and a fourth word exists, whose `,`-separated non-empty
parts are the capabilities.

`stack_archive_checks(lines: &[StackedOnLine], states: &[DependencyState]) -> Vec<(String, String)>`
SHALL give, for the lines the rule keeps, each pair of an `Archived`
candidate folder and another folder whose archive its branch must hold:
every other `Archived` folder and every `Landed` overlap folder, candidates
in line order. `states` holds one state per line, in line order.

`decide_stack_cut(id: &str, lines: &[StackedOnLine], states: &[DependencyState], default_branch: &str, held: &[(String, String)]) -> StackCut`
SHALL apply watcher-and-harness "Stacked cut" and "Stacked halt" to the
lines, where `held` lists the pairs of `stack_archive_checks` whose
candidate branch `osq/<candidate>` holds `openspec/changes/archive/<other>`:

1. A line that is not an overlap line halts with `dependency_changed` when its state is `Unapproved`, with the detail `<folder> was rejected or is no longer approved; approve <id> again`, and when it is `Approved` or `Archived` with a hash other than the line's, with the detail `<folder> was approved again after <id>; approve <id> again`. The first such line, in line order, decides.
2. An overlap line whose state is `Unapproved` is left out of the rest.
3. Any kept line that is `Approved` gives `Wait`.
4. When every kept line is `Landed`, or none is kept, it gives `Cut` with `default_branch`.
5. Otherwise it gives `Cut` with `osq/<candidate>` for the first `Archived` candidate, in line order, whose every pair is in `held`; else `Wait` when a kept line is an overlap line; else a `dependency_diverged` halt with the detail `<folders> archived on separate branches; land one and approve <id> again`, the `Archived` folders joined with ` and `.

#### Scenario: Stacked-on lines
- **WHEN** `parse_stacked_on` reads `001-a sha256:1\n  002-b   sha256:2  overlap  orders,,billing \n003-c\n004-d sha256:4 overlap\n005-e sha256:5 other x\n`, written with `\n` escapes
- **THEN** it returns `001-a` `sha256:1` with no overlap, `002-b` `sha256:2` with the overlap `orders` and `billing`, `004-d` `sha256:4` with no overlap, and `005-e` `sha256:5` with no overlap

#### Scenario: Stack cut decisions
- **WHEN** `decide_stack_cut` decides for the id `003`, the default branch `main` and the row's lines, states and held pairs, where `a` is `001-a` and `b` is `002-b`, a declared line records `sha256:1` for `a` and `sha256:2` for `b`, and an overlap line records the same hash for the capability `orders`
- **THEN** it gives the row's decision:

| Lines and states | Held | Decision |
|---|---|---|
| none | none | `Cut` at `main` |
| `a` `Landed` | none | `Cut` at `main` |
| `a` `Approved(sha256:1)` | none | `Wait` |
| `a` `Unapproved` | none | `dependency_changed` with `001-a was rejected or is no longer approved; approve 003 again` |
| `a` `Approved(sha256:9)` | none | `dependency_changed` with `001-a was approved again after 003; approve 003 again` |
| `a` `Archived(sha256:9)` | none | `dependency_changed` with `001-a was approved again after 003; approve 003 again` |
| `a` `Archived(sha256:1)` | none | `Cut` at `osq/001-a` |
| `a` `Archived(sha256:1)`, `b` `Archived(sha256:2)` | none | `dependency_diverged` with `001-a and 002-b archived on separate branches; land one and approve 003 again` |
| `a` `Archived(sha256:1)`, `b` `Archived(sha256:2)` | `(002-b, 001-a)` | `Cut` at `osq/002-b` |
| `a` `Archived(sha256:1)`, `b` `Landed` | none | `Cut` at `osq/001-a` |
| `a` `Unapproved`, `b` `Approved(sha256:2)` | none | `dependency_changed` with `001-a was rejected or is no longer approved; approve 003 again` |
| overlap `a` `Unapproved` | none | `Cut` at `main` |
| overlap `a` `Approved(sha256:9)` | none | `Wait` |
| overlap `a` `Archived(sha256:9)`, overlap `b` `Archived(sha256:2)` | none | `Wait` |
| overlap `a` `Landed`, overlap `b` `Archived(sha256:2)` | none | `Wait` |
| overlap `a` `Landed`, overlap `b` `Archived(sha256:2)` | `(002-b, 001-a)` | `Cut` at `osq/002-b` |
| overlap `a` `Landed`, overlap `b` `Landed` | none | `Cut` at `main` |

#### Scenario: Archive checks
- **WHEN** `stack_archive_checks` reads the row's lines and states, written as in "Stack cut decisions", with `c` the overlap line `003-c sha256:3 overlap orders`
- **THEN** it gives the row's pairs, in order:

| Lines and states | Pairs |
|---|---|
| `a` `Archived(sha256:1)` | none |
| `a` `Archived(sha256:1)`, `b` `Archived(sha256:2)` | `(001-a, 002-b)`, `(002-b, 001-a)` |
| `a` `Archived(sha256:1)`, `b` `Landed`, `c` `Landed` | `(001-a, 003-c)` |
| `a` `Landed`, overlap `b` `Unapproved` | none |

### Requirement: Languages
`Language` in `osq-core`, exported from the crate root, SHALL be the
languages osq knows, as TypeScript's `LANGUAGE_PRESETS` in
`src/kernel/languages/presets.ts` lists them, in that order: `TypeScript`,
`Rust`, `Python` and `Go`. It derives `Debug`, `Clone`, `Copy`,
`PartialEq`, `Eq`, `PartialOrd`, `Ord` and `Hash`, and `Language::ALL`
holds the four in that order. Its pure methods give each preset's data:

| Language | `id()` | `name()` | `manifests()` | `lock_files()` | `extensions()` |
|---|---|---|---|---|---|
| `TypeScript` | `typescript` | `TypeScript/JavaScript` | `package.json` | `package-lock.json`, `pnpm-lock.yaml`, `yarn.lock` | `.ts`, `.tsx`, `.mts`, `.cts`, `.js`, `.jsx`, `.mjs`, `.cjs` |
| `Rust` | `rust` | `Rust` | `Cargo.toml` | `Cargo.lock` | `.rs` |
| `Python` | `python` | `Python` | `pyproject.toml` | `poetry.lock`, `uv.lock` | `.py` |
| `Go` | `go` | `Go` | `go.mod` | `go.sum` | `.go` |

This is the first piece of a Rust languages adapter (ADR 017): code that
needs a path's language asks it here.

#### Scenario: Language presets
- **WHEN** a test reads `Language::ALL` and each language's methods
- **THEN** they are the table's, in its order

### Requirement: Language of a path
`language_of(path: &str, manifests: &[String]) -> Option<Language>` in
`osq-core`, exported from the crate root, SHALL give a path's language as
TypeScript's `languageOf` in `src/kernel/languages/language-map.ts` does.
`path` is a project-relative POSIX path, and `manifests` the
project-relative POSIX paths of the manifest files that exist, as the
caller found them; it reads no file. A manifest marks its folder as a
package of the language whose `manifests()` holds its file name. It SHALL
find the nearest folder at or above `path`'s folder that holds a package,
and give the language of a package there that claims `path`: one whose
`extensions()` holds `path`'s extension, or whose `manifests()` or
`lock_files()` hold its file name. With no such folder, or no package
there that claims `path`, it SHALL give `None`, without looking further
up.

#### Scenario: Paths and their languages
- **WHEN** `language_of` reads the row's path with the manifests `package.json` and `crates/core/Cargo.toml`
- **THEN** it gives the row's language:

| Path | Language |
|---|---|
| `src/index.ts` | `TypeScript` |
| `pnpm-lock.yaml` | `TypeScript` |
| `package.json` | `TypeScript` |
| `crates/core/src/lib.rs` | `Rust` |
| `crates/core/Cargo.lock` | `Rust` |
| `crates/core/Cargo.toml` | `Rust` |
| `crates/core/notes.md` | none |
| `crates/core/build.ts` | none |
| `crates/core/tests/fixtures/golden.ts` | none |
| `tools/x.rs` | none |
| `top.txt` | none |

#### Scenario: No manifest
- **WHEN** `language_of` reads `src/main.rs`, and then `notes.txt`, with no manifests
- **THEN** it gives none for each

#### Scenario: Two packages in one folder
- **WHEN** `language_of` reads the row's path with the manifests `tools/package.json` and `tools/Cargo.toml`
- **THEN** it gives the row's language:

| Path | Language |
|---|---|
| `tools/a.ts` | `TypeScript` |
| `tools/src/b.rs` | `Rust` |
| `tools/c.py` | none |

### Requirement: Stack circle rule
Core SHALL find the stacked approvals that wait for each other, as a pure
function of their `.run/stacked-on` lines. `stack_circles` takes each stacked
folder with its lines, as "Stack cut rule" parses them, and gives the circles
sorted by their first folder.

A folder leads to another when one of its lines names it, or a folder it leads
to does. Only stacked folders count: a line that names any other folder leads
nowhere. A folder is in a circle when it leads back to itself, and two folders
are in the same circle when each leads to the other.

A `StackCircle` holds:

- `folders`: its folders, sorted.
- `reject`: the folder to reject. It is the first of its folders that no
  declared line of any stacked folder names, since rejecting that one stops no
  other change. Without such a folder it is the first folder.
- `starts`: the circle's folders with a line that names `reject`, sorted, when
  no declared line names `reject`, and otherwise none.

Its `command()` is `osq reject <id> --reason "waits in a circle"` for
`reject`. Its `detail()` is `<ids> wait for each other; after this command,
wait for <starts> to start, then approve <id> again`, or, with no `starts`,
`<ids> wait for each other; after this command, change what <id> waits for,
then approve it again`. An id is the folder's leading digits, or its whole name
without any, `<ids>` and `<starts>` are joined by `, `, and `<id>` is that of
`reject`.

#### Scenario: Circles of stacked approvals
- **WHEN** `stack_circles` reads the row's stacked folders, each written as its folder, a colon and its lines separated by `;`
- **THEN** it gives the row's circles, each written as its folders, then `reject`, then `starts`:

| Stacked folders | Circles |
|---|---|
| `404-a: 407-d x overlap c`, `405-b: 404-a x`, `406-c: 405-b x`, `407-d: 406-c x` | `404-a 405-b 406-c 407-d`, reject `407-d`, starts `404-a` |
| `001-a: 002-b x`, `002-b:` with no lines | none |
| `001-a: 009-z x overlap c` | none |
| `001-a: 002-b x`, `002-b: 001-a x` | `001-a 002-b`, reject `001-a`, starts none |
| `001-a: 002-b x overlap c`, `002-b: 001-a x overlap c` | `001-a 002-b`, reject `001-a`, starts `002-b` |
| `001-a: 002-b x overlap c`, `002-b: 001-a x overlap c`, `003-c: 001-a x` | `001-a 002-b`, reject `002-b`, starts `001-a` |
| `001-a: 003-c x overlap c`, `002-b: 003-c x overlap c`, `003-c: 001-a x; 002-b x` | `001-a 002-b 003-c`, reject `003-c`, starts `001-a 002-b` |
| `001-a: 002-b x`, `002-b: 001-a x`, `003-c: 004-d x overlap c`, `004-d: 003-c x` | `001-a 002-b`, reject `001-a`, starts none; then `003-c 004-d`, reject `004-d`, starts `003-c` |

#### Scenario: Circle texts
- **WHEN** the texts of the first and the only circle of the first and fourth rows of "Circles of stacked approvals", and of a circle of `alpha` and `beta` whose lines name each other as overlaps, are read
- **THEN** they are:

| Circle | `command()` | `detail()` |
|---|---|---|
| first row | `osq reject 407 --reason "waits in a circle"` | `404, 405, 406, 407 wait for each other; after this command, wait for 404 to start, then approve 407 again` |
| fourth row | `osq reject 001 --reason "waits in a circle"` | `001, 002 wait for each other; after this command, change what 001 waits for, then approve it again` |
| `alpha` and `beta` | `osq reject alpha --reason "waits in a circle"` | `alpha, beta wait for each other; after this command, wait for beta to start, then approve alpha again` |

### Requirement: Verify script git identity
After its toolchain and nextest checks and before any other cargo command,
`scripts/verify-rust.sh` SHALL take the machine's own git settings away from
every command it runs, the mutation check included. A test that needs a git
identity it does not set then fails on a developer's machine as it does in
Rust CI. The script unsets `EMAIL`, `GIT_AUTHOR_NAME`, `GIT_AUTHOR_EMAIL`,
`GIT_COMMITTER_NAME` and `GIT_COMMITTER_EMAIL`, and exports
`GIT_CONFIG_GLOBAL=/dev/null`, `GIT_CONFIG_NOSYSTEM=1`, `GIT_CONFIG_COUNT=1`,
`GIT_CONFIG_KEY_0=user.useConfigOnly` and `GIT_CONFIG_VALUE_0=true`. The last
three stop git from making an identity up from the machine's name.

#### Scenario: Verify script hides the machine's git identity
- **WHEN** the corpus test in `crates/core/tests/verify_git_identity_corpus.rs` runs `sh scripts/verify-rust.sh` from the repository root with a stub `cargo` first on `PATH`, `OSQ_DIFF` naming a diff that touches only `crates/core/src/lib.rs`, a `HOME` whose `.gitconfig` sets `user.name` and `user.email`, and `EMAIL`, `GIT_AUTHOR_NAME`, `GIT_AUTHOR_EMAIL`, `GIT_COMMITTER_NAME` and `GIT_COMMITTER_EMAIL` all set; the stub answers the pinned cargo version and a new enough nextest version without recording them, and for every other call records its first argument and whether `git var GIT_AUTHOR_IDENT` and `git var GIT_COMMITTER_IDENT` succeed when run in `/`
- **THEN** the script exits 0, and the recorded calls are `fmt`, `clippy`, `doc`, `nextest`, `test` and `mutants` in that order, with both `git var` commands failing in every one

### Requirement: OpenSpec parity pin
The OpenSpec version the Rust parity tests compare with SHALL be pinned in the
private workspace package `packages/openspec-parity`, whose only dependency
is the development dependency `@fission-ai/openspec` at the exact version
`2.4.2`. Nothing else SHALL use that package. The root `package.json` keeps
the version TypeScript osq runs, so each of the two reads its own.

#### Scenario: Two pinned versions
- **WHEN** both manifests, `pnpm-workspace.yaml` and `pnpm-lock.yaml` are read
- **THEN** `packages/openspec-parity/package.json` is private with `@fission-ai/openspec` `2.4.2` as its only dependency of any kind, the workspace lists `packages/openspec-parity`, the lock file's importer for it resolves `2.4.2`, and the root manifest's `@fission-ai/openspec` is `1.13.1`

### Requirement: Access
`osq-core` SHALL hold `Access`, the four levels of ADR 034 section 3 that
say who may use a command or an operation through a server: `Read`, anyone
who reaches it; `Plan`, also a planner; `Human`, only a person's tap or
forwarded command; and `Local`, nobody. `Access::default()` SHALL be
`Local`. `Command` and `Operation` SHALL each hold a public `access`, which
their `new` sets to the default and their builder `with_access(access)`
sets, so what names no access is never reached through a server.

#### Scenario: Access is closed by default
- **WHEN** a test outside `osq-core` reads the `access` of the row's value
- **THEN** it is the row's level:

| Value | Level |
|---|---|
| `Access::default()` | `Local` |
| `Command::new("land", "Lands a change", "<id>")` | `Local` |
| the same command with `with_access(Access::Human)` | `Human` |
| `Operation::new("graph", "Every change")` | `Local` |
| the same operation with `with_access(Access::Plan)` | `Plan` |

### Requirement: Operations
`osq-core` SHALL hold, in its `operation` module and with no IO, the plain
data of ADR 034 section 2, exported from the crate root and naming no
transport:

- `Operation`, with the public fields `name`, `summary`, `access`,
  `path: Option<String>`, its path under a server's `/api/`, such as
  `changes/{change}`, and `inputs: Vec<OperationInput>`. `Operation::new(name,
  summary)` gives no path and no inputs; the builder `at_path(path)` sets
  the path and `with_input(name, description)` appends an
  `OperationInput { name, description }`.
- `Call`, one call of an operation, with `root: PathBuf`, `operation:
  String` and `input: serde_json::Value`, an object with one member per
  input, built with `Call::new(root, operation, input)`.
- `Reply`, what an operation gives, with `document: serde_json::Value`,
  built with `Reply::json(document)`.

All four structs SHALL be `#[non_exhaustive]` and derive `Clone`, `Debug`,
`PartialEq` and `Eq`. `Call` and `Reply` SHALL also derive `Serialize` and
`Deserialize`, so both can cross a process.

#### Scenario: Operation values
- **WHEN** a test outside `osq-core` builds `Operation::new("graph", "Every change and how they depend")`, `Operation::new("greet", "Greets by name").with_access(Access::Read).at_path("greetings/{name}").with_input("name", "who to greet")`, `Call::new("/p", "greet", json!({ "name": "ada" }))` and `Reply::json(json!([1]))`
- **THEN** the first operation holds its name and summary, no path and no inputs; the second holds the path `greetings/{name}` and one input `name` described `who to greet`; and the call and the reply hold what they were given

#### Scenario: Calls and replies serialize
- **WHEN** the call above and `Reply::json(json!({ "greeting": "hello ada" }))` are written as JSON and read back
- **THEN** the JSON is `{"root":"/p","operation":"greet","input":{"name":"ada"}}` and `{"document":{"greeting":"hello ada"}}`, and each value read back equals the one written

### Requirement: Feature operations
The `Feature` trait SHALL gain two methods with defaults, so a feature that
offers no operation does not change: `operations(&self) -> Vec<Operation>`,
none by default, and `call(&self, call: &Call) -> Result<Reply,
FeatureError>`, by default `FeatureError::unknown_operation` with the call's
operation. The trait SHALL stay object safe.

#### Scenario: Operation defaults
- **WHEN** a test feature implements only `name`, `commands` and `run`
- **THEN** its `operations` is empty, and its `call` of `greet` gives `FeatureError::unknown_operation("greet")`

#### Scenario: A feature answers an operation
- **WHEN** that feature and a second one, `greeter`, which lists the operation `greet` and answers with the call's `name`, are held in that order as a `Vec<Box<dyn Feature>>`, and `greet` is called on the first feature that lists it
- **THEN** that feature is `greeter`; with the input `{"name":"ada"}` it gives the document `{"greeting":"hello ada"}`, and with `{}` its own `FeatureError::not_found("nobody to greet")`

### Requirement: Operation errors
`FeatureError` SHALL also be `UnknownOperation` with the operation's name,
for an operation the feature does not offer; `NotFound` with a message, for
a call that asks for what does not exist; and `Conflict` with a message, for
a call that cannot be answered as things stand, such as a selector two
changes match. They are built with `FeatureError::unknown_operation(name)`,
`FeatureError::not_found(message)` and `FeatureError::conflict(message)`,
each variant is `#[non_exhaustive]`, and `stderr()` is empty for each.

#### Scenario: Operation error text
- **WHEN** the error in the row is displayed
- **THEN** it reads the row's text:

| Error | Text |
|---|---|
| `FeatureError::unknown_operation("greet")` | `unknown operation: greet` |
| `FeatureError::not_found("no change matches 7")` | `no change matches 7` |
| `FeatureError::conflict("two changes match 7")` | `two changes match 7` |

### Requirement: Tools
`osq-core` SHALL hold, with no IO, what marks a command or an operation as a
tool an AI client may call (ADR 034 section 6). An item that is not marked is
no tool.

- `CommandTool`, with the public fields `description` and `inputs:
  Vec<ToolInput>`, is built with `CommandTool::new(description)` and the
  builders `with_input(name, description)` and `with_optional_input(name,
  description)`, which append a `ToolInput { name, description, required }`.
  The inputs are the command's arguments, in order. Both structs SHALL be
  `#[non_exhaustive]` and derive `Clone`, `Debug`, `PartialEq` and `Eq`.
- `Command` SHALL hold a public `tool: Option<CommandTool>`, `None` from
  `new` and set by the builder `as_tool(tool)`.
- `Operation` SHALL hold a public `tool: bool`, false from `new` and set by
  the builder `as_tool()`. `tool_inputs()` SHALL give its inputs as
  `ToolInput`s, each one required.

#### Scenario: Tool marks
- **WHEN** a test outside `osq-core` builds a command, then marks it with a `CommandTool` that has the input `name` and the optional input `greeting`, and builds an operation with the input `name`, then marks it
- **THEN** neither is a tool before its mark; the command then holds the description and both inputs in order, `name` required and `greeting` not; and the operation is a tool whose `tool_inputs()` is `name`, required

### Requirement: Notice limits
`NoticeLimits` in `osq-core` SHALL hold when a change's plan is worth a notice
before its approval: `max_shown`, how many notices lead; `max_tasks` and
`max_resolved_files`, the most tasks and existing files of one task's scope
without a notice; `quick_tasks` and `quick_requirements`, the most tasks and
requirements of a plan that needs only a quick look; `wide_uses`, how many parts
make a part that they use a widely used one; and `rule_paths`, scope patterns of the project's own rule
files. It derives `Debug`, `Clone`, `PartialEq` and `Eq`.

#### Scenario: Default notice limits
- **WHEN** a test reads `NoticeLimits::default()`
- **THEN** it has `max_shown` 5, `max_tasks` 6, `max_resolved_files` 15, `quick_tasks` 2, `quick_requirements` 3, `wide_uses` 10 and no `rule_paths`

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
