## ADDED Requirements

### Requirement: Stream activity
`read_stream_activity` SHALL give what each event stream of a change folder,
each `.run/events/<stream>.jsonl` that reads as text, says its runs did: first
the streams named by a number, in number order, then the rest by name. A
folder without streams gives none. Lines that are not JSON are ignored.
`is_task` says whether the stream's name is a number.

Each stream has the number of `started` events as `attempts`, whether the
first attempt reached a `done` event, every finite `cost` in file order, and
the number of attempts that hold such a cost. `measured_ms` is the sum "Task
sizes" calls `duration_ms`. `elapsed_ms` is the time from the first
`started` to the last `exited` event; without both, or with the exit before
the start, it is the time between the earliest and the latest event. A time
that is not above 0 gives none.

`tokens` sums the `tokens` events by harness and model, in the order each pair
first appears. An event's own non-empty `harness` and `model` win over those
of the last `started` event; a null `model` means none; a `started` event
without a model clears it, and one without a harness keeps the last. Each
count is the first member below that is a finite number, else what the last
column says:

| Count | Members | Otherwise |
|---|---|---|
| `input` | `input`, `input_tokens`, `promptTokens`, `prompt` | 0 |
| `output` | `output`, `output_tokens`, `candidateTokens`, `candidate`, `completionTokens` | 0 |
| `reasoning` | `reasoningTokens`, `reasoning`, `thinking_tokens` | 0 |
| `cached_input` | `cached_input`, `cachedTokens`, `cache_read_tokens`, `cache`, `cache.read` | the reported total less the other three, not below 0; 0 without a total |
| `total` | `total`, `totalTokens` | the sum of the other four |

#### Scenario: Streams of a change
- **WHEN** a folder holds the streams `10`, `validator`, `2`, whose first lines are `not json` and blank, and an empty `change`, and a file `3.txt`; another folder holds no streams
- **THEN** the first gives `2`, `10`, `change` and `validator`, of which the first two are tasks, with 1, 1, 0 and 1 attempts, and the second gives none

#### Scenario: Activity of a stream
- **WHEN** a stream holds a `tokens` event with cost 4, a measures start at 03:00:00, a start, a `tokens` event with cost 0.25, a `done`, a measures end at 03:02:00.5, and a second start
- **THEN** it has 2 attempts, a first attempt that passed, the costs 4 and 0.25, 1 attempt with a cost, and 120,500 measured milliseconds

#### Scenario: Time of a stream
- **WHEN** a stream holds the row's events
- **THEN** its elapsed milliseconds are the row's:

| Events | Elapsed |
|---|---|
| `verify_ran` 02:00:00, `started` 03:00:00, `exited` 03:01:00, `started` 03:05:00, `exited` 03:06:00.250, `done` 04:00:00 | 360250 |
| `started` 03:00:00, `done` 03:02:00, `verify_ran` 02:59:00 | 180000 |
| `exited` 03:00:00, `started` 03:01:00 | 60000 |
| `started` 03:00:00, `exited` 03:00:00, `done` 03:09:00 | none |
| `started` 03:00:00 | none |
| `started` with the time `soon` | none |

#### Scenario: Tokens of an event
- **WHEN** a stream holds one `tokens` event with the row's data
- **THEN** its counts are the row's, for an empty harness and no model:

| Data | input | cached | output | reasoning | total |
|---|---|---|---|---|---|
| `{"input":5,"cached_input":3,"output":2,"reasoning":1}` | 5 | 3 | 2 | 1 | 11 |
| `{"input_tokens":5,"cache_read_tokens":3,"output_tokens":2,"thinking_tokens":1,"total":7}` | 5 | 3 | 2 | 1 | 7 |
| `{"promptTokens":5,"candidateTokens":2,"reasoningTokens":1,"totalTokens":20}` | 5 | 12 | 2 | 1 | 20 |
| `{"prompt":5,"candidate":2,"totalTokens":6}` | 5 | 0 | 2 | 0 | 6 |
| `{"input":null,"prompt":5,"completionTokens":2,"cachedTokens":4}` | 5 | 4 | 2 | 0 | 11 |
| `{"input":5,"cache":4}` | 5 | 4 | 0 | 0 | 9 |
| `{"input":5,"cache":{"read":4,"write":9}}` | 5 | 4 | 0 | 0 | 9 |
| `{"input":"5","output":1}` | 0 | 0 | 1 | 0 | 1 |

#### Scenario: Tokens by model
- **WHEN** a stream holds, in order: `tokens` with input 1; `started` with the harness `pi` and the model `a`; `tokens` with input 1; `tokens` with input 2, output 3, cached 4 and reasoning 5; `tokens` with input 1, the harness `agy` and the model `b`; `tokens` with input 1, an empty harness and a null model; `tokens` with input 1 and an empty model; `started` with an empty model; `tokens` with input 1
- **THEN** its uses are, in order, no harness and no model with input 1; `pi` and `a` with input 4, cached 4, output 3, reasoning 5 and total 16; `agy` and `b` with input 1; and `pi` with no model with input 2

### Requirement: Planning sessions
`read_planning_sessions` SHALL give the planning sessions `.run/plan.jsonl` of
a change folder records, by the time of their first `plan_started` record. A
record counts when it is JSON with a non-empty `sessionId` and `timestamp` and
an object `data`. A session without a `plan_started` record is left out; its
first `plan_started` and first `plan_exited` records win over later ones.

A session has its start's `harness`, empty without one, and its non-empty
`model`. An exit gives `wallSeconds`, 0 without one, and from `usage` each of
`inputTokens`, `outputTokens`, `cachedTokens`, `reasoningTokens` and `cost`
that is a finite number of 0 or more. "Planning token models" SHALL read its
sessions the same way.

#### Scenario: Sessions of a plan record
- **WHEN** the file holds an exit of a session that never started, a start of `late` at time 3 with the harness `claude` and an empty model, a start of `early` at 2 with `codex` and `m`, a second start of `early` at 1 with `pi`, two exits of `early` of which the first has 60.5 wall seconds, 1, 2, 3 and 4 tokens and the cost 0.5, a start of `odd` at 4 without data members, an exit of `odd` with -1 wall seconds and the cost `"1"`, a start without a session id, one without a time, a `plan_ready` record and a line that is not JSON
- **THEN** the sessions are `codex` with `m` and its first exit, `claude` with no model and no exit, and one with no harness or model whose exit has 0 wall seconds and nothing reported; a folder without the file gives none

### Requirement: Change times
`read_change_times` SHALL give when a change was created, approved and
archived, each as its file writes it: `created` is the brief's trimmed,
non-blank frontmatter `date`, else the manifest's `createdAt`; `approved` is
the manifest's `approvedAt` while `.run/approved` exists; `archived` is the
time of the last `archived` event in `.run/events/change.jsonl` whose time
reads as one. A manifest time that does not read as one counts as absent, and
so does a file that does not read.

#### Scenario: Times of a change
- **WHEN** a change folder holds the row's files, with the manifest's two times 2026-10-01T02:00:00.000Z where the row does not say otherwise
- **THEN** its times are the row's:

| Files | Created | Approved | Archived |
|---|---|---|---|
| a brief dated `2026-10-01`, the manifest, the approval, and `archived` events at 05:00, 06:00 and `soon` before a `landed` one at 07:00 | `2026-10-01` | `2026-10-01T02:00:00.000Z` | `2026-10-01T06:00:00.000Z` |
| the manifest and the approval | `2026-10-01T02:00:00.000Z` | `2026-10-01T02:00:00.000Z` | none |
| the manifest | `2026-10-01T02:00:00.000Z` | none | none |
| a brief with a blank date, a manifest with the times `soon`, and the approval | none | none | none |
| nothing | none | none | none |
