## ADDED Requirements

### Requirement: Dead reaction
For a `dead` event delivered to a change folder, `react` SHALL decide
whether to retry the event's task by itself, as TypeScript's
`decideDeadTask` in `src/watcher/auto-retry.ts` does, from the files as
they are when it runs. With `<tree>` and `<id>` as "Approval reaction"
finds them, the config rust-config `load_config` gives for the reaction's
root, and `<task>` the event's task, it SHALL write nothing and return an
`Output` with empty text when any of these holds, checked in this order:

- the config's `gates.auto_retries` is 0;
- `.run/dead/<task>.md` does not exist in the folder, so an event delivered
  again after its retry changes nothing;
- the marker's frontmatter `reason` is not one of the eligible reasons:
  `verify_red`, `change_verify_red`, `undeclared_test_change`,
  `verify_path_missing`, `denied_dependency`, `vcs_violation`,
  `scope_violation`, `own_folder_path`, `no_result`, `crashed`, `timeout`
  and `provider_unavailable`;
- the task is stuck, as "Stuck tasks" says;
- the reason is `provider_unavailable` and "Provider retry" refuses it;
- the reason is another one and the automatic retries spent are not below
  `gates.auto_retries`.

The automatic retries spent are the `retry` events of the folder's
`.run/events/<task>.jsonl` whose `automatic` is true, whose `reason` is not
`provider_unavailable`, and whose timestamp is not before the cutoff. The
cutoff is the later, as text, of the `approvedAt` string of the folder's
`.run/manifest.json`, when that file reads as a JSON object holding one,
and the timestamp of the stream's last `retry` event whose `automatic` is
not true; with neither, every such event counts. A line that rust-core
`parse_event_line` refuses is passed over.

Otherwise `react` SHALL retry the task as `retry <id> <task>` retries a
task of an active change in `<tree>`, as "Retry refusals" and "Retry
record" say, without "Plan edits refusal", with one difference: the `retry`
event holds `automatic` true. A config that does not load, a refusal or a
write error SHALL fail the reaction with that error, writing nothing more,
so the next delivery decides again.

#### Scenario: Eligible deaths are retried once
- **WHEN** `react` runs for a `dead` event for task `1` with the row's reason, timestamped `2026-11-02T10:00:00.000Z`, on a scratch project with git off whose change folder `001-a` holds `tasks/1.md`, `.run/approved` with the folder's seal, `.run/manifest.json` holding `{"approvedAt":"2026-11-01T00:00:00.000Z"}`, `.run/dead/1.md` holding `---\nreason: <reason>\n---\nfailed\n`, and `.run/events/1.jsonl` holding that event's line
- **THEN** the result is the row's, and running `react` again with the same event leaves every file under `.run/` as the first run left it:

| Reason | Result |
|---|---|
| each of `verify_red`, `change_verify_red`, `undeclared_test_change`, `verify_path_missing`, `denied_dependency`, `vcs_violation`, `scope_violation`, `own_folder_path`, `no_result`, `crashed` and `timeout` | an `Output` with empty text; `.run/dead/` holds `1.1.md` and no `1.md`, and the last line of `1.jsonl` is a `retry` event with the target `1`, the row's reason, the attempt 2 and `automatic` true |
| each of `blocked`, `baseline_red`, `spec_conflict` and `not-a-reason` | an `Output` with empty text, and every file under `.run/` keeps its bytes |

#### Scenario: Automatic retries are bounded
- **WHEN** `react` runs as in "Eligible deaths are retried once" for the reason `verify_red`, with the row's `osq.toml` in the project root and the row's lines in `1.jsonl` before the `dead` event's line, where `A<time>` is a `retry` event for the target `1` with the reason `verify_red`, the attempt 2 and `automatic` true, `P<time>` the same with the reason `provider_unavailable`, and `M<time>` the same as `A<time>` with no `automatic`, each timestamped `<time>` of 2026-11-02 unless the row names another day
- **THEN** the task is retried as that scenario's first row says, or nothing under `.run/` changes, as the row says:

| `osq.toml` | Earlier lines | Result |
|---|---|---|
| none | `A09:00` | nothing changes |
| none | `A09:00`, `M09:30` | retried |
| none | `M09:30`, `A09:45` | nothing changes |
| none | `A` on 2026-10-31 at `09:00` | retried |
| none | `P09:00` | retried |
| none | a line holding `not json`, then `A09:00` | nothing changes |
| `[gates]\nautoRetries = 2` | `A09:00` | retried |
| `[gates]\nautoRetries = 2` | `A09:00`, `A09:30` | nothing changes |
| `[gates]\nautoRetries = 0` | none | nothing changes |
| none, and `.run/manifest.json` removed | `A` on 2026-10-31 at `09:00` | nothing changes |
| none, and `.run/dead/1.md` removed | none | nothing changes |

#### Scenario: Dead reaction failures
- **WHEN** `react` runs as in "Eligible deaths are retried once" for the reason `verify_red` after the row's setup
- **THEN** it gives the row's error and every file under `.run/` keeps its bytes:

| Setup | Error |
|---|---|
| `tasks/1.md` gains a line after `.run/approved` was written | the `Failed` error `retry 001 1` gives on a copy of that folder |
| `osq.toml` holding `[gates]\nautoRetries = -1` | a `Failed` error for the command `retry` whose message is the display of rust-config `load_config`'s error for that root |

### Requirement: Provider retry
A `provider_unavailable` death SHALL have its own budget and wait, as
TypeScript's `decideProviderRetry` gives it, and SHALL never be stuck. The
dead reaction refuses it when `gates.provider_retries` is 0, or when the
`retry` events of the task's stream whose `automatic` is true, whose
`reason` is `provider_unavailable` and whose timestamp is not before the
cutoff of "Dead reaction" are not fewer than `gates.provider_retries`.

Otherwise the reaction SHALL retry the task as "Dead reaction" says, and
first make the wait a hold the loop reads (ADR 031, section 1): with
`<until>` the `dead` event's timestamp plus `gates.provider_retry_delay`,
when `<until>` is after the current time and rust-storage
`read_usage_pause` of the folder gives no record whose `until` is at or
after it, it writes the folder's `.run/paused.md` with rust-storage
`write_durable`, holding `---\ntask: "<task>"\nuntil: "<until>"\nsource: "wait"\n---\nprovider unavailable\n`,
`<until>` in ISO 8601 UTC to the millisecond. The Rust loop then starts
nothing before `<until>` and wakes at it (rust-loop "Pass holds" and "Pass
wake inputs"), so the retried task starts when the wait is over.

#### Scenario: Provider deaths wait and have their own budget
- **WHEN** `react` runs as in "Eligible deaths are retried once" for the reason `provider_unavailable`, with the `dead` event timestamped as the row says, the row's `osq.toml`, and the row's earlier lines as "Automatic retries are bounded" names them
- **THEN** the task is retried as that scenario's first row says, with the reason `provider_unavailable`, or nothing under `.run/` changes, and `.run/paused.md` is the row's:

| Event time | `osq.toml` | Earlier lines | Result | `.run/paused.md` |
|---|---|---|---|---|
| `2020-01-01T00:00:00.000Z` | none | none | retried | absent |
| `2999-01-01T00:00:00.000Z` | `[gates]\nproviderRetryDelaySeconds = 120` | none | retried | `---\ntask: "1"\nuntil: "2999-01-01T00:02:00.000Z"\nsource: "wait"\n---\nprovider unavailable\n` |
| `2020-01-01T00:00:00.000Z` | `[gates]\nproviderRetryDelaySeconds = 120` | none | retried | absent |
| `2999-01-01T00:00:00.000Z` | `[gates]\nproviderRetryDelaySeconds = 120` | none, and `.run/paused.md` holds a pause for task `2` until `2999-06-01T00:00:00.000Z` with the source `harness` | retried | keeps its bytes |
| `2999-01-01T00:00:00.000Z` | `[gates]\nproviderRetryDelaySeconds = 120` | none, and `.run/paused.md` holds a pause for task `2` until `2999-01-01T00:01:00.000Z` with the source `harness` | retried | the second row's text |
| `2020-01-01T00:00:00.000Z` | none | `P09:00`, `P09:10`, `P09:20` | nothing changes | absent |
| `2020-01-01T00:00:00.000Z` | none | `P09:00`, `P09:10`, `P09:20`, `M09:30` | retried | absent |
| `2020-01-01T00:00:00.000Z` | none | `P09:00`, `P09:10`, `A09:20` | retried | absent |
| `2020-01-01T00:00:00.000Z` | `[gates]\nproviderRetries = 0` | none | nothing changes | absent |
| `2020-01-01T00:00:00.000Z` | `[gates]\nautoRetries = 0` | none | nothing changes | absent |
| `2020-01-01T00:00:00.000Z` | none | `A09:00` | retried | absent |

### Requirement: Stuck tasks
Before it spends a retry on a death whose reason is not
`provider_unavailable`, the dead reaction SHALL mark a task that failed the
same way twice as stuck, as TypeScript's `markStuck` does, and not retry
it. A marker's fingerprint is its frontmatter `fingerprint` when that is a
non-empty string; a marker without one has no fingerprint. The task is
stuck when `.run/dead/<task>.md` has a fingerprint and the retained marker
`.run/dead/<task>.<n>.md` with the highest number `<n>` has the same one.

For a stuck task whose active marker's frontmatter already holds `stuck`
true, the reaction SHALL write nothing. Otherwise it SHALL insert the line
`stuck: true` directly before the line that closes the marker's
frontmatter, keeping every other byte, write the marker with rust-storage
`write_durable`, and append to `.run/events/<task>.jsonl` one `stuck` event
with the task and the fingerprint, through rust-core `event_line`, with the
current time. Either way it returns an `Output` with empty text.

Computing a fingerprint for a marker that stores none, as TypeScript's
`markerFingerprint` does, is not part of this requirement.

#### Scenario: Same failure twice is stuck
- **WHEN** `react` runs as in "Eligible deaths are retried once" for the row's reason, with `.run/dead/1.md` holding `---\nreason: <reason>\n` and the row's frontmatter lines before `---\nfailed\n`, and the row's retained markers in `.run/dead/`, each holding `---\nreason: verify_red\nfingerprint: <fingerprint>\n---\nfailed\n`
- **THEN** the result is the row's, and running `react` again with the same event leaves every file under `.run/` as the first run left it:

| Reason | Frontmatter lines | Retained markers | Result |
|---|---|---|---|
| `verify_red` | `fingerprint: sha256:aa` | `1.1.md` with `sha256:aa` | stuck |
| `verify_red` | `fingerprint: sha256:aa` | `1.1.md` with `sha256:bb` | retried to `1.2.md`, attempt 3 |
| `verify_red` | `fingerprint: sha256:aa` | `1.1.md` with `sha256:aa`, `1.2.md` with `sha256:bb` | retried to `1.3.md`, attempt 4 |
| `verify_red` | `fingerprint: sha256:aa` | `1.2.md` with `sha256:aa`, `1.10.md` with `sha256:bb` | retried to `1.11.md`, attempt 12 |
| `verify_red` | `fingerprint: sha256:aa` | `1.2.md` with `sha256:bb`, `1.10.md` with `sha256:aa` | stuck |
| `verify_red` | `fingerprint: sha256:aa` | `2.1.md` with `sha256:aa` | retried to `1.1.md`, attempt 2 |
| `verify_red` | none | `1.1.md` holding `---\nreason: verify_red\n---\nfailed\n` | retried to `1.2.md`, attempt 3 |
| `verify_red` | `fingerprint: ""` | `1.1.md` holding `---\nreason: verify_red\nfingerprint: ""\n---\nfailed\n` | retried to `1.2.md`, attempt 3 |
| `verify_red` | `fingerprint: sha256:aa`, `stuck: true` | `1.1.md` with `sha256:aa` | every file under `.run/` keeps its bytes |
| `provider_unavailable`, the event timestamped `2020-01-01T00:00:00.000Z` | `fingerprint: sha256:aa` | `1.1.md` with `sha256:aa` | retried to `1.2.md`, attempt 3 |

A stuck row gives an `Output` with empty text, `.run/dead/1.md` holds `---\nreason: verify_red\nfingerprint: sha256:aa\nstuck: true\n---\nfailed\n`, the retained markers keep their bytes, and the last line of `1.jsonl` is a `stuck` event whose `task` is `1` and whose `fingerprint` is `sha256:aa`, with no `retry` event in the file. A retried row renames `1.md` to the row's file and ends `1.jsonl` with a `retry` event with the row's attempt and `automatic` true.

## MODIFIED Requirements

### Requirement: Approval reaction
`RetryFeature`'s `reacts_to` SHALL give `EventKind::Approved` and
`EventKind::Dead`, in that order. For an `approved` event its `react` SHALL
clear the steering triggers of a change a human approved again, as
TypeScript's `retireSteering` in `src/core/spec/approve-steer.ts` does
through `retrySpec`, as the first reaction of ADR 030. For an `approved`
event delivered to a change folder, with `<tree>` the folder's parent's
parent's parent and `<id>` the folder name's leading digits, `react` SHALL
take each of the event's `targets`, in order, and:

- skip the target, writing nothing, when neither
  `.run/regressed/<target>.md` nor, for a task, `.run/dead/<target>.md`
  exists in the folder, or when the folder's `.run/events/<target>.jsonl`
  holds, with a timestamp not before the `approved` event's, a `retry` event
  whose `target` is the target, or a `regressed` or `dead` event whose
  `task` is the target, so an event delivered again changes nothing and
  never clears a failure recorded after the approval, such as the stop
  rust-approve "Default-branch approval" records when its sync stops;
- otherwise retry the target as `retry <id> <target>` retries a target of an
  active change in `<tree>`, as "Retry refusals", "Retry record" and "Scope
  recertification" say, without "Plan edits refusal", since the approval
  just committed the plan.

A refusal or a write error SHALL fail the reaction with that `FeatureError`,
leaving the targets before it retired, so the next delivery skips them and
tries the rest. With every target handled, and for an event that is neither
`approved` nor `dead`, `react` SHALL return an `Output` with empty text; an
event of such a kind writes nothing. A `dead` event is handled as "Dead
reaction" says.

#### Scenario: Retry reacts to approvals
- **WHEN** a test reads `RetryFeature`'s `reacts_to`
- **THEN** it is `[EventKind::Approved, EventKind::Dead]`

#### Scenario: Approval reaction retires triggers
- **WHEN** `react` runs with a `Reaction` for an `approved` event with the row's `targets`, timestamped now, on a scratch project with git off whose change folder `001-a` holds `tasks/1.md` and `tasks/2.md`, `.run/approved` with the folder's seal, `.run/dead/1.md` with `reason: blocked` and `.run/regressed/change.md` with `reason: verify_red`
- **THEN** it gives an `Output` with empty text, and the folder's `.run/` holds the row's files in place of those two markers, each `retry` line in `<target>.jsonl` with the row's `attempt` and the marker's reason; running `react` again with the same event leaves every file under `.run/` as it was:

| Targets | Files |
|---|---|
| `1` | `dead/1.1.md`, `regressed/change.md`, `events/1.jsonl` with attempt 2 |
| `change`, `1` | `dead/1.1.md`, `regressed/change.1.md`, `events/change.jsonl` and `events/1.jsonl`, each with attempt 2 |
| `2` | `dead/1.md`, `regressed/change.md`, and no event file |
| none | `dead/1.md`, `regressed/change.md`, and no event file |

#### Scenario: Later failures are kept
- **WHEN** `react` runs for an `approved` event with the `targets` `1` on the folder of "Approval reaction retires triggers", then a new `.run/dead/1.md` with `reason: verify_red` is written, and `react` runs again with the same event
- **THEN** the second run gives an `Output` with empty text, and `.run/dead/1.md` and `events/1.jsonl` keep the bytes they had before it

#### Scenario: Approval reaction refusals
- **WHEN** `react` runs for an `approved` event with the row's `targets` on the folder of "Approval reaction retires triggers" after the row's setup
- **THEN** it gives the `Failed` error that `retry 001 <target>` gives for the row's first refused target on a copy of that folder, and the row's files are as it says:

| Setup | Targets | Files |
|---|---|---|
| `.run/running/2.pid` holding `{"pid":999999,"startedAt":0}` | `1`, `change` | `dead/1.1.md` and `events/1.jsonl` written, `regressed/change.md` kept and no `events/change.jsonl` |
| `tasks/1.md` gains a line after `.run/approved` was written | `1` | `dead/1.md` kept and no event file |

#### Scenario: Other events are passed over
- **WHEN** `react` runs for a `rejected` event on the folder of "Approval reaction retires triggers"
- **THEN** it gives an `Output` with empty text and every file under `.run/` keeps its bytes

#### Scenario: Failures recorded after the approval are kept
- **WHEN** `react` runs for an `approved` event with the `targets` `change` and `1` on the folder of "Approval reaction retires triggers", after the row's line, timestamped one second after the event, is appended to the row's stream
- **THEN** it gives an `Output` with empty text, the row's target keeps its marker and its stream gains no `retry` line, and the other target is retired with attempt 2:

| Stream | Line | Kept target |
|---|---|---|
| `change.jsonl` | a `regressed` event whose `task` is `change` and whose `reason` is `sync_conflict` | `change` |
| `1.jsonl` | a `dead` event whose `task` is `1` and whose `reason` is `blocked` | `1` |
| `1.jsonl` | a `regressed` event whose `task` is `1` | `1` |
