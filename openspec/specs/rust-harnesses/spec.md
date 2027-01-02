# rust-harnesses Specification

## Purpose
The harnesses kernel starts one harness tool per role, such as Claude Code, OpenCode or Pi, passes it the prompt, and translates its stream into events.

## Requirements

### Requirement: Code ownership
<!-- source: crates/kernel/harnesses/** -->
The rust-harnesses capability SHALL own the `osq-kernel-harnesses`
crate: its manifest, its source, its tests and their fixtures.

#### Scenario: Harnesses crate ownership
- **WHEN** file ownership is resolved for the harnesses kernel
- **THEN** system maps `crates/kernel/harnesses/**` to rust-harnesses

### Requirement: Process runner
`run_process(spec, on_line)` in `osq-kernel-harnesses` SHALL start
`spec.program` with `spec.args`, in the folder `spec.cwd`, with exactly
the variables in `spec.env` and no other variable of the calling
process (ADR 007), with stdin closed and stdout and stderr read by the
runner. `spec` is a `ProcessSpec` with the fields `program`, `args`,
`cwd`, `env` (a `BTreeMap<String, String>`), `timeout` (an
`Option<Duration>`, `None` for no timeout) and `kill_grace` (a
`Duration`). `on_line` is a `&mut dyn FnMut(&str)`.

- Each stdout line SHALL be passed to `on_line` on the calling thread,
  in the order the program wrote them, while the program runs, without
  its `\n`. A line that is empty or holds only whitespace SHALL NOT be
  passed. A last line with no `\n` SHALL be passed. Bytes that are not
  UTF-8 are replaced, as `String::from_utf8_lossy` does.
- Stderr SHALL be collected whole into the outcome's `stderr`, read
  while the program runs so a full pipe never blocks it.
- The program SHALL start as the leader of its own process group, and
  every signal the runner sends SHALL go to that whole group, as rust-harnesses
  "Process groups" says.
- When `timeout` is set and the program still runs that long after it
  started, the runner SHALL ask its group to stop with `SIGTERM`, and SHALL
  kill the group with `SIGKILL` when the program still runs `kill_grace`
  later. The run then counts as timed out.
- After the program exits, the runner SHALL wait at most `kill_grace`
  for its stdout to close, so a background child that keeps stdout open
  does not hold the run.

The result SHALL be a `ProcessOutcome` with `exit_code` (an `i32`),
`timed_out`, `stalled`, as rust-harnesses "Process stall" says, and
`stderr`. A run that did not time out has the program's
exit code, or `1` when a signal ended it. A timed-out run has the
program's exit code when it has one other than `0`, and `124`
otherwise. A program that cannot be started SHALL be
`ProcessError::Spawn { program, message }`, with `message` the
operating system's error text, and `on_line` is never called.

#### Scenario: Runs of small scripts
- **WHEN** `run_process` runs `/bin/sh` with the arguments `-c` and each script below, in a new temporary folder, with the row's environment, a `kill_grace` of 300 milliseconds and the row's timeout
- **THEN** `on_line` receives the row's lines in order, the outcome has the row's exit code and timed-out flag, and each run returns in under 5 seconds:

| Script | Environment | Timeout | Lines | Exit code | Timed out |
|---|---|---|---|---|---|
| `printf 'one\ntwo\n'` | none | none | `one`, `two` | 0 | false |
| `exit 7` | none | none | none | 7 | false |
| `printf 'a\n\n   \nb'` | none | none | `a`, `b` | 0 | false |
| `printf '%s\n' "${OSQ_PROBE-unset}" "${CARGO_MANIFEST_DIR-unset}"` | `OSQ_PROBE=probe` | none | `probe`, `unset` | 0 | false |
| `kill -KILL $$` | none | none | none | 1 | false |
| `trap 'exit 0' TERM; echo started; i=0; while [ $i -lt 100 ]; do sleep 0.1; i=$((i+1)); done` | none | 300 ms | `started` | 124 | true |
| `trap 'echo stopping; exit 3' TERM; echo started; i=0; while [ $i -lt 100 ]; do sleep 0.1; i=$((i+1)); done` | none | 300 ms | `started`, `stopping` | 3 | true |
| `trap '' TERM; echo started; i=0; while [ $i -lt 100 ]; do sleep 0.1; i=$((i+1)); done` | none | 300 ms | `started` | 124 | true |
| `(sleep 10) & echo done` | none | none | `done` | 0 | false |

#### Scenario: Stderr, folder and stop timing
- **WHEN** `run_process` runs `/bin/sh -c 'echo err >&2; pwd -P; exit 2'` in a new temporary folder with no variables, and runs the `trap 'echo stopping; exit 3' TERM` row above with a `kill_grace` of 5 seconds
- **THEN** the first outcome has exit code 2 and `stderr` `err\n`, and its one line is the folder's canonical path; the second returns in under 5 seconds, since the program stopped on `SIGTERM` before the grace passed

#### Scenario: Program that cannot start
- **WHEN** `run_process` runs the program `/nonexistent/osq-program`
- **THEN** it returns `ProcessError::Spawn` naming `/nonexistent/osq-program`, and `on_line` is never called

### Requirement: Pi arguments
`pi_args(settings, prompt)` in `osq-kernel-harnesses` SHALL return pi's
arguments for one headless task run, as TypeScript's `buildPiArgs`
builds them: `--mode`, `json`, `--no-session`, `--no-approve`,
`--offline`, `--no-extensions`, `--no-skills` and
`--no-prompt-templates`, then `--provider <provider>`, `--model
<model>` and `--thinking <thinking>` in that order for each setting
that is set and not blank after trimming, given trimmed, then `--` and
`prompt` as one argument. `settings` is a `PiSettings` with the
`Option<String>` fields `provider`, `model` and `thinking`; choosing
them is the runners' work.

#### Scenario: Arguments for pi settings
- **WHEN** `pi_args` builds the arguments for each row's settings and the prompt `Do task 1.\nThen exit.`
- **THEN** it returns the eight base arguments followed by the row's arguments, the prompt last as one argument:

| Provider | Model | Thinking | Arguments after the base |
|---|---|---|---|
| none | none | none | `--`, prompt |
| `deepseek` | `deepseek-flash` | `high` | `--provider`, `deepseek`, `--model`, `deepseek-flash`, `--thinking`, `high`, `--`, prompt |
| `  deepseek  ` | empty | `   ` | `--provider`, `deepseek`, `--`, prompt |
| none | `m1` | none | `--model`, `m1`, `--`, prompt |

### Requirement: Pi stream events
`pi_line_events(line, project_root, state)` in `osq-kernel-harnesses`
SHALL turn one line of pi's `--mode json` stdout into the core `Event`s
TypeScript's `processPiStdoutLine` writes for it, in the same order,
without timestamps; writing them is not this kernel's work. `state` is
a `PiStreamState`, created with `Default`, that remembers tool calls
across lines, and its `settled()` SHALL be true once a line of type
`agent_settled` was read. A field counts below only when it has the
named JSON kind; a string counts only when it is not empty.

- A line that is blank after trimming, is not JSON or is not a JSON
  object gives no event, and so does any `type` not named below.
- `tool_execution_start` gives one `Tool` event. Its `tool` is
  `toolName`, or `tool` without one. Its summary is `args.command` for
  `bash`; `args.path` for `read`, `edit` and `write`; `args.pattern`,
  else `args.path`, for `grep`, `find` and `ls`; and the compact JSON
  text of `args` for any other tool, `{}` when `args` is not an object.
  A missing value gives an empty summary. The summary is cut to its
  first 60 characters and then the project root is stripped: with
  trailing `/` and `\` removed from the root, unless the root is empty,
  `/` or `\`, every `<root>/` and `<root>\` is removed, and then every
  `<root>` followed by the end, whitespace or one of `"'()[]{},;:` is
  replaced by `.`. With a `toolCallId`, the call's tool and its
  `args.path` are remembered.
- `tool_execution_end` whose `isError` is exactly `false` gives one
  `FileChanged` event when its tool, the remembered one for its
  `toolCallId`, else its `toolName`, is `edit` or `write`, and it has a
  path, the remembered one, else `args.path`. An absolute path is made
  relative to the project root as Node's `path.relative` does, `..`
  for each root folder it leaves; a relative path is kept as written.
- `message_end` whose `message.role` is `assistant` gives a `Text`
  event when `message.content` is an array holding parts of type
  `text` with text, their texts joined by `\n`, and then a `Tokens`
  event when `message.usage` is an object: `promptTokens` from
  `input`, `candidateTokens` from `output`, each 0 when absent,
  `totalTokens` from `totalTokens`, else their sum, and `cachedTokens`
  from `cacheRead`, `reasoningTokens` from `reasoning`, `cost` from
  `usage.cost.total` as written, `provider` from `message.provider`
  and `model` from `message.model`, each only when present.
- `auto_retry_start` and `auto_retry_end` give one `HarnessRetry`
  event with `phase` `start` or `end`, `attempt` from `attempt`, else
  0, `maxAttempts` and `delayMs` when present, `success` when it is a
  boolean, and `error` from the first of `errorMessage`, `finalError`
  and `error` that is present.

A token count, `attempt`, `maxAttempts` or `delayMs` counts only when it
is a whole number of at least 0; any other number counts as absent.

#### Scenario: Captured pi run matches TypeScript
- **WHEN** each line of `crates/kernel/harnesses/tests/fixtures/pi/pi-run.jsonl`, a captured pi run, is read in order with the project root `/work/project` and one state
- **THEN** the events, each with its 1-based line number, its `type` and its `data`, equal `crates/kernel/harnesses/tests/golden/pi-run-events.json`, which TypeScript's `processPiStdoutLine` wrote for the same lines, and the state is settled after the last line and not before it

#### Scenario: Edge lines match TypeScript
- **WHEN** each line of `crates/kernel/harnesses/tests/fixtures/pi/pi-edges.jsonl` is read in order with the project root `/work/project` and one state
- **THEN** the events, each with its 1-based line number, its `type` and its `data`, equal `crates/kernel/harnesses/tests/golden/pi-edges-events.json`, which TypeScript's `processPiStdoutLine` wrote for the same lines

#### Scenario: Counts that are not whole numbers
- **WHEN** the line `{"type":"message_end","message":{"role":"assistant","usage":{"input":1.5,"output":-2,"totalTokens":3}}}` is read
- **THEN** it gives one `Tokens` event with `promptTokens` 0, `candidateTokens` 0, `totalTokens` 3 and no other field

### Requirement: Process stop after a line
`run_process_until(spec, on_line)` in `osq-kernel-harnesses` SHALL run
one program as `run_process` does, with `on_line` a
`&mut dyn FnMut(&str) -> bool`. The first time `on_line` returns `true`,
the runner SHALL ask the program to stop with `SIGTERM` when it still
runs `spec.kill_grace` later, and SHALL kill it with `SIGKILL` when it
still runs `spec.kill_grace` after that; a later `true` does not move
either deadline. A stop SHALL NOT count as a timeout: the outcome has
the program's exit code, or `1` when a signal ended it, and `timed_out`
false. When `spec.timeout` passes before the program exits, the run
times out as `run_process` says, stop or no stop. `run_process` SHALL
behave as `run_process_until` with an `on_line` that returns `false`.

#### Scenario: Stop after a settled line
- **WHEN** `run_process_until` runs `/bin/sh` with the arguments `-c` and each script below, in a new temporary folder, with no variables, a `kill_grace` of 300 milliseconds and no timeout, and `on_line` returns `true` for the line `settled` and `false` for any other line
- **THEN** `on_line` receives the row's lines in order, the outcome has the row's exit code and `timed_out` false, and each run returns in under 5 seconds and no sooner than the row's least duration:

| Script | Lines | Exit code | Least duration |
|---|---|---|---|
| `trap 'echo stopping; exit 5' TERM; echo settled; i=0; while [ $i -lt 100 ]; do sleep 0.1; i=$((i+1)); done` | `settled`, `stopping` | 5 | 300 ms |
| `trap '' TERM; echo settled; i=0; while [ $i -lt 100 ]; do sleep 0.1; i=$((i+1)); done` | `settled` | 1 | 600 ms |
| `echo settled; echo after` | `settled`, `after` | 0 | none |
| `trap 'echo stopping; exit 5' TERM; echo working; i=0; while [ $i -lt 10 ]; do sleep 0.1; i=$((i+1)); done` | `working` | 0 | 900 ms |

### Requirement: Pi binary
`resolve_pi_binary(setting, env)` in `osq-kernel-harnesses` SHALL return
the pi program as TypeScript's `resolvePiBinary` does, from inputs its
caller gives: `setting` (an `Option<&str>`, the configured binary)
trimmed when it is set and not blank, else the variable `OSQ_PI_PATH`
of `env` (a `&BTreeMap<String, String>`, the caller's environment)
trimmed when it is set and not blank, else `pi`.

#### Scenario: Binary choices
- **WHEN** `resolve_pi_binary` runs with each row's setting and environment
- **THEN** it returns the row's program:

| Setting | `OSQ_PI_PATH` | Program |
|---|---|---|
| `  /opt/pi/bin/pi  ` | `/env/pi` | `/opt/pi/bin/pi` |
| `   ` | ` /env/pi ` | `/env/pi` |
| none | `/env/pi` | `/env/pi` |
| none | `  ` | `pi` |
| none | not set | `pi` |

### Requirement: Pi version assessment
`assess_pi_version(raw, range)` in `osq-kernel-harnesses` SHALL assess
one `pi --version` text as TypeScript's `assessPiVersion` does, against
a tested range its caller gives. `range` is a `PiVersionRange` with the
fields `min` and `max`, each a `[u64; 3]`; its `Display` writes
`>=<min> <<max>`, each version as its three parts joined by `.`, such
as `>=0.87.0 <0.88.0`. The result SHALL be a `PiVersionAssessment` with
`version` (a `String`), `tested` (a `bool`) and `warning` (an
`Option<String>`):

- `version` is `raw` trimmed, then its first line trimmed.
- The first run of digits, `.`, digits, `.` and digits in `version`
  gives its three parts as whole numbers; a part too large for a `u64`
  counts as no run.
- `tested` is true when the parts are at least `min` and less than
  `max`, compared part by part from the first; `warning` is then
  absent.
- With no run, `warning` is `Pi version "<version>" is outside the
  tested range <range>`; outside the range it is `Pi <version> is
  outside the tested range <range>`.

#### Scenario: Versions against the tested range
- **WHEN** `assess_pi_version` assesses each row's text against the range with `min` `[0, 87, 0]` and `max` `[0, 88, 0]`
- **THEN** it returns the row's version, tested flag and warning:

| Text | Version | Tested | Warning |
|---|---|---|---|
| `0.87.3\n` | `0.87.3` | true | none |
| `  pi 0.87.0 (build 5)\nextra` | `pi 0.87.0 (build 5)` | true | none |
| `v0.87.12-beta` | `v0.87.12-beta` | true | none |
| `0.88.0` | `0.88.0` | false | `Pi 0.88.0 is outside the tested range >=0.87.0 <0.88.0` |
| `0.86.99` | `0.86.99` | false | `Pi 0.86.99 is outside the tested range >=0.87.0 <0.88.0` |
| `0.9.0` | `0.9.0` | false | `Pi 0.9.0 is outside the tested range >=0.87.0 <0.88.0` |
| `1.0.0` | `1.0.0` | false | `Pi 1.0.0 is outside the tested range >=0.87.0 <0.88.0` |
| `1.2` | `1.2` | false | `Pi version "1.2" is outside the tested range >=0.87.0 <0.88.0` |
| empty | empty | false | `Pi version "" is outside the tested range >=0.87.0 <0.88.0` |
| `0.99999999999999999999.0` | `0.99999999999999999999.0` | false | `Pi version "0.99999999999999999999.0" is outside the tested range >=0.87.0 <0.88.0` |

### Requirement: Pi preflight
`preflight_pi(request)` in `osq-kernel-harnesses` SHALL check pi before
a run as TypeScript's `preflightPi` does, with every input from its
caller. `request` is a `PiPreflight` with the fields `bin` (a
`String`), `provider` (an `Option<String>`), `cwd` (a `PathBuf`), `env`
(a `BTreeMap<String, String>`), `timeout` and `kill_grace` (each a
`Duration`) and `range` (a `PiVersionRange`). Each program it starts
runs through `run_process` with `request`'s `cwd`, `env`, `timeout` and
`kill_grace`.

- It SHALL run `<bin> --version`. When that run cannot start, or exits
  other than 0, which includes a timeout, it SHALL fail with
  `PiPreflightError::Binary { bin }`, displayed `Pi binary not found or
  failed: <bin>`. Otherwise the version text is the first stdout line,
  else the first stderr line that is not blank, else empty.
- On success it SHALL return a `PiReady` with `version` and `warning`
  from `assess_pi_version` on that text and `request.range`; printing
  the warning is the caller's work.
- When `provider` trimmed is set and not blank, it SHALL then run
  `<bin> auth check --provider <provider> --json` with the trimmed
  provider, as TypeScript's `runPiAuthCheck` does. Its stdout lines,
  joined by `\n`, are read as a JSON object; any other text counts as
  no object. A field counts only when it is a string that is not blank,
  and is trimmed. The run fails when it cannot start, times out or
  exits other than 0. The status is the object's `status`, else `error`
  when the run failed, else `unknown`. The reason is the object's
  `reason`, else, when the run failed, the start error's display, `pi
  auth check timed out`, or `pi auth check exited with code <code>`.
- A status other than `ready` SHALL fail with
  `PiPreflightError::Credentials { provider, detail }`, `detail` the
  reason, else the status, displayed `Pi credentials not ready for
  provider <provider>: <detail>. Run: pi auth check --provider
  <provider>`.

The fake pi programs the harness tests run,
`crates/kernel/harnesses/tests/fixtures/fake-pi/preflight.sh` and
`crates/kernel/harnesses/tests/fixtures/fake-pi/run.sh`, SHALL be
committed executable and run in place by their absolute path, never
copied or written by a test. Writing an executable and then starting it
while other tests fork can fail with `ETXTBSY`, as 251's mutation
baseline did. A test that needs a program named `pi` on a `PATH` SHALL
use a symlink or a `PATH` entry that points at the committed file.

#### Scenario: Preflight with a fake pi
- **WHEN** `preflight_pi` runs `crates/kernel/harnesses/tests/fixtures/fake-pi/preflight.sh` in place as `bin`, with a new temporary folder as `cwd`, a `timeout` of 2 seconds, a `kill_grace` of 300 milliseconds, the range `>=0.87.0 <0.88.0`, the row's provider and exactly the row's variables; for `--version` the fake prints `FAKE_PI_VERSION` to stdout and `FAKE_PI_VERSION_STDERR` to stderr, each when not empty, and exits with `FAKE_PI_VERSION_EXIT`, else 0; for `auth` it writes its arguments one per line to `auth-args.txt` in its working directory, waits 10 seconds when `FAKE_PI_AUTH_WAIT` is `1`, prints `FAKE_PI_AUTH` when it is not empty, and exits with `FAKE_PI_AUTH_EXIT`, else 0
- **THEN** each run returns the row's result in under 5 seconds:

| Provider | Variables | Result |
|---|---|---|
| none | `FAKE_PI_VERSION=0.87.1` | `PiReady` with version `0.87.1` and no warning, and no `auth-args.txt` |
| `   ` | `FAKE_PI_VERSION=0.87.1`, `FAKE_PI_AUTH_EXIT=1` | `PiReady` with version `0.87.1` and no warning, and no `auth-args.txt` |
| none | `FAKE_PI_VERSION=0.90.0` | `PiReady` with version `0.90.0` and the warning `Pi 0.90.0 is outside the tested range >=0.87.0 <0.88.0` |
| none | `FAKE_PI_VERSION_STDERR=0.87.2` | `PiReady` with version `0.87.2` and no warning |
| none | none | `PiReady` with an empty version and the warning `Pi version "" is outside the tested range >=0.87.0 <0.88.0` |
| none | `FAKE_PI_VERSION=0.87.1`, `FAKE_PI_VERSION_EXIT=2` | `Pi binary not found or failed: <the fake's path>` |
| ` deepseek ` | `FAKE_PI_VERSION=0.87.1`, `FAKE_PI_AUTH={"status":"ready","provider":"deepseek"}` | `PiReady` with version `0.87.1`, and `auth-args.txt` holds `auth`, `check`, `--provider`, `deepseek`, `--json` |
| `deepseek` | `FAKE_PI_VERSION=0.87.1`, `FAKE_PI_AUTH={"status":"missing","reason":"No API key found for deepseek"}`, `FAKE_PI_AUTH_EXIT=1` | `Pi credentials not ready for provider deepseek: No API key found for deepseek. Run: pi auth check --provider deepseek` |
| `deepseek` | `FAKE_PI_VERSION=0.87.1`, `FAKE_PI_AUTH={"status":"expired","reason":"  "}`, `FAKE_PI_AUTH_EXIT=2` | `Pi credentials not ready for provider deepseek: expired. Run: pi auth check --provider deepseek` |
| `deepseek` | `FAKE_PI_VERSION=0.87.1`, `FAKE_PI_AUTH=not json` | `Pi credentials not ready for provider deepseek: unknown. Run: pi auth check --provider deepseek` |
| `deepseek` | `FAKE_PI_VERSION=0.87.1`, `FAKE_PI_AUTH=["ready"]` | `Pi credentials not ready for provider deepseek: unknown. Run: pi auth check --provider deepseek` |
| `deepseek` | `FAKE_PI_VERSION=0.87.1`, `FAKE_PI_AUTH_EXIT=3` | `Pi credentials not ready for provider deepseek: pi auth check exited with code 3. Run: pi auth check --provider deepseek` |
| `deepseek` | `FAKE_PI_VERSION=0.87.1`, `FAKE_PI_AUTH_WAIT=1` | `Pi credentials not ready for provider deepseek: pi auth check timed out. Run: pi auth check --provider deepseek` |

#### Scenario: Pi binary that cannot start
- **WHEN** `preflight_pi` runs with the `bin` `/nonexistent/pi`
- **THEN** it fails with `PiPreflightError::Binary`, displayed `Pi binary not found or failed: /nonexistent/pi`

#### Scenario: Fake pi programs run in place
- **WHEN** a test reads the modes of `crates/kernel/harnesses/tests/fixtures/fake-pi/preflight.sh` and `crates/kernel/harnesses/tests/fixtures/fake-pi/run.sh`
- **THEN** each mode has the owner, group and other execute bits set

### Requirement: Pi harness
`PiHarness` in `osq-kernel-harnesses` SHALL implement the runners
kernel's `Harness` port for pi, running one task as TypeScript's
`PiAdapter.spawn` does. `PiHarness::new(bin, settings, kill_grace)`
takes the program (a `String`), a `PiSettings` and a `Duration`, and
`with_preflight(self, ready: &PiReady) -> PiHarness` returns the same
harness carrying the version `preflight_pi` read for that program.

- `agent_env()` SHALL return, in this order, the names TypeScript's
  `HARNESS_AGENT_ENV.pi` lists: `ANTHROPIC_API_KEY`,
  `ANTHROPIC_AUTH_TOKEN`, `ANTHROPIC_OAUTH_TOKEN`, `OPENAI_API_KEY`,
  `AZURE_OPENAI_API_KEY`, `AZURE_OPENAI_BASE_URL`,
  `AZURE_OPENAI_RESOURCE_NAME`, `AZURE_OPENAI_API_VERSION`,
  `AZURE_OPENAI_DEPLOYMENT_NAME_MAP`, `DEEPSEEK_API_KEY`,
  `GEMINI_API_KEY`, `GROQ_API_KEY`, `CEREBRAS_API_KEY`, `XAI_API_KEY`,
  `FIREWORKS_API_KEY`, `TOGETHER_API_KEY`, `OPENROUTER_API_KEY`,
  `AI_GATEWAY_API_KEY`, `ZAI_API_KEY`, `MISTRAL_API_KEY`,
  `MINIMAX_API_KEY`, `MOONSHOT_API_KEY`, `OPENCODE_API_KEY`,
  `KIMI_API_KEY` and `PI_CODING_AGENT_DIR`.
- `harness_version()` SHALL return the `version` of the `PiReady` last
  given to `with_preflight`, and `None` when none was given or that
  version is blank, as TypeScript records `harnessVersion` only when
  its probe read one.
- `start(request, on_event)` SHALL run `run_process_until` with the
  program `bin`, the arguments `pi_args` builds from the settings'
  `provider` and `thinking`, the request's `model` when set, else the
  settings' `model`, and the request's `prompt`, in the request's
  `cwd`, with exactly the request's `env` (ADR 007), the request's
  `timeout` and `kill_grace`.
- Each stdout line SHALL go through `pi_line_events`, with the
  request's `cwd` as the project root and one new `PiStreamState` per
  start, and each event SHALL reach `on_event` in order as it arrives.
  `on_line` returns `true` once the state is settled, so pi is stopped
  `kill_grace` after its `agent_settled` line.
- A program that cannot start SHALL be a `StartError` whose `message`
  is the `ProcessError`'s display, and `on_event` is not called.
- A settled start SHALL be a `HarnessExit` with exit code 0, `timed_out`
  false and no `error`; any other start has the outcome's exit code and
  `timed_out`.
- The `error` of a start that did not settle and exited 0 SHALL be
  absent. For any other start that did not settle it is, in this order:
  when stderr holds `No API key found`, stderr trimmed, `\n` and `Pi
  credentials are missing. Run: pi auth check --provider <provider>`,
  `<provider>` being the settings' provider trimmed, or `default` when
  it is not set or blank; else, when it timed out, `Task execution timed
  out`; else stderr when it is not blank; else absent.

#### Scenario: Pi tasks with a fake pi
- **WHEN** a `PiHarness` whose program is `crates/kernel/harnesses/tests/fixtures/fake-pi/run.sh`, run in place, with the settings provider `deepseek`, model `m-settings` and thinking `high`, and a `kill_grace` of 300 milliseconds starts a request with a new temporary folder as `cwd`, the prompt `Do task 1.`, the model `m-role`, the row's timeout and exactly the variable `FAKE_PI_MODE=<row's mode>`; the fake writes its arguments one per line to `args.txt` in its working directory, then in mode `settle` and `settle-stubborn` prints the four lines below and runs for 10 seconds, leaving on `SIGTERM` with exit code 143 in `settle` and ignoring `SIGTERM` in `settle-stubborn`; in `missing-key` writes `No API key found for deepseek.` to stderr and exits 1; in `fail` writes `boom` to stderr and exits 2; and in `hang` runs for 10 seconds:

```
{"type":"tool_execution_start","toolCallId":"c1","toolName":"write","args":{"path":"notes.md"}}
{"type":"tool_execution_end","toolCallId":"c1","toolName":"write","isError":false}
{"type":"message_end","message":{"role":"assistant","content":[{"type":"text","text":"done"}]}}
{"type":"agent_settled"}
```

- **THEN** each start returns in under 5 seconds and no sooner than the row's least duration, with the row's exit, events and exit `error`:

| Mode | Timeout | Exit code | Timed out | Events | Exit `error` | Least duration |
|---|---|---|---|---|---|---|
| `settle` | none | 0 | false | `Tool` `write` with summary `notes.md`, `FileChanged` `notes.md`, `Text` `done` | none | 300 ms |
| `settle-stubborn` | none | 0 | false | `Tool` `write` with summary `notes.md`, `FileChanged` `notes.md`, `Text` `done` | none | 600 ms |
| `missing-key` | none | 1 | false | none | `No API key found for deepseek.\nPi credentials are missing. Run: pi auth check --provider deepseek` | none |
| `fail` | none | 2 | false | none | `boom\n` | none |
| `hang` | 300 ms | 124 | true | none | `Task execution timed out` | 300 ms |

#### Scenario: Pi start arguments and defaults
- **WHEN** the `settle` row above runs once with the request's model `m-role`, once with no request model, and the `missing-key` row runs with settings that have no provider
- **THEN** the first `args.txt` holds `pi_args` for provider `deepseek`, model `m-role`, thinking `high` and the prompt `Do task 1.`; the second holds the same with model `m-settings`; and the third start's exit `error` is `No API key found for deepseek.\nPi credentials are missing. Run: pi auth check --provider default`

#### Scenario: Pi harness that cannot start
- **WHEN** a `PiHarness` with the program `/nonexistent/pi` starts a request
- **THEN** it returns a `StartError` whose message starts `cannot start /nonexistent/pi: `, and `on_event` is never called

#### Scenario: Pi agent names
- **WHEN** `agent_env()` is read from a `PiHarness`
- **THEN** it returns the 25 names above in that order

#### Scenario: Real pi run
- **WHEN** the test `crates/kernel/harnesses/tests/real_pi_run.rs`, marked ignored, runs with the variable `OSQ_PI_INTEGRATION` set to `1`, and starts a `PiHarness` with `resolve_pi_binary(None, <the test's environment>)`, the provider from `OSQ_PI_PROVIDER` when set, and a `kill_grace` of 5 seconds, in a new temporary folder, with the prompt `Reply with the word done and nothing else.`, a timeout of 300 seconds, and the environment `role_env` builds for the agent role from the test's environment and the harness's `agent_env()`
- **THEN** the start exits 0 and gives at least one `Text` event; without `OSQ_PI_INTEGRATION` set to `1` the test returns at once and passes

#### Scenario: Pi harness version
- **WHEN** `harness_version()` is read from a `PiHarness` built with `PiHarness::new` and then, per row, given the row's `PiReady` through `with_preflight`
- **THEN** it returns the row's version:

| `PiReady` given | `harness_version()` |
|---|---|
| none | none |
| version `0.87.1`, no warning | `0.87.1` |
| version `pi 9.0.0`, warning `outside` | `pi 9.0.0` |
| version empty, warning `outside` | none |
| version `   `, no warning | none |

### Requirement: Pi harness from config
`PiSettings::from_config(pi: &PiConfig) -> PiSettings` in
`osq-kernel-harnesses` SHALL copy the rust-config `PiConfig`'s
`provider`, `model` and `thinking`. `PiHarness::from_config(config:
&Config, env: &BTreeMap<String, String>) -> PiHarness` SHALL equal
`PiHarness::new` with `resolve_pi_binary(config.pi.bin.as_deref(), env)`,
`PiSettings::from_config(&config.pi)` and
`config.timeouts.harness_kill_grace`. `PiHarness` SHALL derive
`PartialEq` and `Eq` as well as `Debug` and `Clone`.

#### Scenario: Pi harness built from osq.toml
- **WHEN** `PiHarness::from_config` runs with `parse_config` of the row's text and the row's `OSQ_PI_PATH`
- **THEN** it equals `PiHarness::new` with the row's program, settings and kill grace:

| Text | `OSQ_PI_PATH` | Program | Provider | Model | Thinking | Kill grace |
|---|---|---|---|---|---|---|
| empty | not set | `pi` | none | none | none | 5000 ms |
| empty | `/env/pi` | `/env/pi` | none | none | none | 5000 ms |
| `[pi]\nbin = "/opt/pi/bin/pi"\nprovider = "deepseek"\nmodel = "deepseek/deepseek-flash"\nthinking = "high"` | `/env/pi` | `/opt/pi/bin/pi` | `deepseek` | `deepseek/deepseek-flash` | `high` | 5000 ms |
| `[pi]\nmodel = "m1"\n[timeouts]\nharnessKillGracePeriodMs = 300` | not set | `pi` | none | `m1` | none | 300 ms |

### Requirement: Verify command
`run_verify(request: &VerifyRequest) -> Result<VerifyOutcome,
ProcessError>` in `osq-kernel-harnesses` SHALL run `request.command` as
`runVerificationCommand` does: through `/bin/sh -c` in `request.cwd`, in
its own process group, stdin closed. Past `request.timeout` the group gets
`SIGTERM`, then `SIGKILL` after `request.kill_grace`. After the shell
exits, the runner waits at most `kill_grace` for the output pipes to
close. A shell that cannot start is `ProcessError::Spawn`.

#### Scenario: Verify runs of small commands
- **WHEN** `run_verify` runs each row's command in a new temporary folder, given as its canonical path, with the source environment `PATH` set to the test's `PATH`, no configured or agent names, no change, no diff, a `kill_grace` of 300 milliseconds and the row's timeout
- **THEN** the outcome has the row's output, exit code and timed-out flag, and each run returns in under 5 seconds:

| Command | Timeout | Output | Exit code | Timed out |
|---|---|---|---|---|
| `echo out; sleep 0.2; echo err >&2; exit 3` | none | `out\nerr\n` | 3 | false |
| `printf 'a\n\n   \nb'` | none | `a\n\n   \nb` | 0 | false |
| `kill -KILL $$` | none | empty | 1 | false |
| `echo started; sleep 10` | 300 ms | `started\n` | 1 | true |
| `(sleep 10) & echo done` | none | `done\n` | 0 | false |
| `pwd -P; echo "$(pwd -P)/src/a.rs:1"` | none | `.\nsrc/a.rs:1\n` | 0 | false |

#### Scenario: Verify stops the whole group
- **WHEN** `run_verify` runs `sh -c 'sleep 1; echo late > late.txt' & echo started; wait` in a new temporary folder with a timeout of 300 milliseconds and a `kill_grace` of 300 milliseconds, and the test then waits 1.5 seconds
- **THEN** the outcome is timed out with exit code 1 and output `started\n`, and `late.txt` does not exist in the folder

#### Scenario: Verify shell that cannot start
- **WHEN** `run_verify` runs with a `cwd` that does not exist
- **THEN** it returns `ProcessError::Spawn` naming `/bin/sh`

### Requirement: Verify environment
The command SHALL see exactly `role_env(EnvRole::Verify, source_env,
configured_env, agent_env, extra)` with no extra, then `OSQ_CHANGE` set to
`request.change` and `OSQ_DIFF` to `request.diff`, each removed when
`None` even if the source holds it, then every `request.extra_env`
variable set last. So a model key the agent names list never reaches
verify, even when it is configured (ADR 007).

#### Scenario: Verify variables
- **WHEN** `run_verify` runs `printf '%s\n' "${OSQ_CHANGE-unset}" "${OSQ_DIFF-unset}" "${OSQ_MUTANT-unset}" "${DEEPSEEK_API_KEY-unset}" "${ANTHROPIC_API_KEY-unset}" "${CI-unset}"` with the configured names `DEEPSEEK_API_KEY` and `CI`, the agent names `DEEPSEEK_API_KEY` and `ANTHROPIC_API_KEY`, and the row's source, change, diff and extra variables
- **THEN** its output is the row's six lines, each followed by `\n`:

| Source | Change | Diff | Extra | Lines |
|---|---|---|---|---|
| `DEEPSEEK_API_KEY=sk-model`, `ANTHROPIC_API_KEY=sk-ant`, `CI=true` | `/p/openspec/changes/001-a` | `/tmp/d/change.patch` | none | `/p/openspec/changes/001-a`, `/tmp/d/change.patch`, `unset`, `unset`, `unset`, `true` |
| `OSQ_CHANGE=/stale`, `OSQ_DIFF=/stale` | none | none | none | `unset`, `unset`, `unset`, `unset`, `unset`, `unset` |
| none | `/p/c` | none | `OSQ_MUTANT=1`, `OSQ_CHANGE=/x` | `/x`, `unset`, `1`, `unset`, `unset`, `unset` |

### Requirement: Verify outcome
`VerifyOutcome` SHALL hold `exit_code` (an `i32`), `timed_out`, `output`
and `duration`. `output` is stdout and stderr in the order the runner read
them, decoded as `String::from_utf8_lossy` does, then made relative to
`cwd` as `relativizeToolSummary` does: `<cwd>/` is removed and `<cwd>`
followed by the end, whitespace or one of `"'()[]{},;:` becomes `.`. A
timed-out run has exit code 1, and so does a run a signal ended.

#### Scenario: Verify outcome duration
- **WHEN** `run_verify` runs `sleep 0.3` with no timeout
- **THEN** the outcome's `duration` is at least 300 milliseconds and under 5 seconds, and its exit code is 0

### Requirement: Pi usage limit
`pi_line_events` SHALL also give one `UsageLimit` event for a
`message_end` line whose `message.role` is `assistant`, whose
`message.stopReason` is `error` and whose `message.errorMessage` is a
non-empty string holding, in any ASCII letter case, one of pi 0.87.0's
account-limit texts: `GoUsageLimitError`, `FreeUsageLimitError`,
`Monthly usage limit reached`, `available balance`, `insufficient_quota`,
`out of budget`, `quota exceeded` or `billing`, the errors pi itself
refuses to retry because the account hit a limit, or DeepSeek's
`insufficient balance`. The event comes
after the `Text` and `Tokens` events "Pi stream events" gives for the
line, with `error` set to `errorMessage` and no `resetsAt`, since pi
reports no reset time. TypeScript's pi adapter writes no usage limit, so
this is the one event the Rust pi stream gives that TypeScript's
`processPiStdoutLine` does not; every other line still gives exactly
TypeScript's events.

#### Scenario: Pi usage limits
- **WHEN** `pi_line_events` reads each row's line with the project root `/work/project` and a fresh state
- **THEN** it gives the row's events, in order:

| Line | Events |
|---|---|
| `{"type":"message_end","message":{"role":"assistant","content":[],"stopReason":"error","errorMessage":"429 Monthly usage limit reached"}}` | `UsageLimit` with `error` `429 Monthly usage limit reached` |
| `{"type":"message_end","message":{"role":"assistant","content":[],"stopReason":"error","errorMessage":"Error: INSUFFICIENT_QUOTA"}}` | `UsageLimit` with `error` `Error: INSUFFICIENT_QUOTA` |
| `{"type":"message_end","message":{"role":"assistant","content":[{"type":"text","text":"partial"}],"usage":{"input":1,"output":2},"stopReason":"error","errorMessage":"Out Of Budget this month"}}` | `Text` with `partial`; `Tokens` with `promptTokens` 1, `candidateTokens` 2 and `totalTokens` 3; `UsageLimit` with `error` `Out Of Budget this month` |
| `{"type":"message_end","message":{"role":"assistant","content":[],"stopReason":"error","errorMessage":"402 Insufficient Balance"}}` | `UsageLimit` with `error` `402 Insufficient Balance` |
| `{"type":"message_end","message":{"role":"assistant","content":[],"stopReason":"error","errorMessage":"503 overloaded"}}` | none |
| `{"type":"message_end","message":{"role":"assistant","content":[],"stopReason":"stop","errorMessage":"quota exceeded"}}` | none |
| `{"type":"message_end","message":{"role":"assistant","content":[],"stopReason":"error"}}` | none |
| `{"type":"message_end","message":{"role":"assistant","content":[],"stopReason":"error","errorMessage":""}}` | none |
| `{"type":"message_end","message":{"role":"assistant","content":[],"stopReason":"error","errorMessage":42}}` | none |
| `{"type":"message_end","message":{"role":"user","content":[],"stopReason":"error","errorMessage":"billing"}}` | none |

### Requirement: Process table
`read_processes(proc_root: &Path) -> Option<ProcessTable>` in
`osq-kernel-harnesses` SHALL read a Linux `/proc`-shaped folder. It returns
`None` when `proc_root` is not a folder or `<proc_root>/uptime` does not
read. Otherwise `ProcessTable { uptime_seconds, processes }` holds the
first number of `uptime`, and one `ProcessEntry { pid, ppid,
age_seconds, cwd, command, ignores_term }` per entry of `proc_root`
whose name is all ASCII digits, in pid order:

- `ppid` and the start time come from `<pid>/stat`, read after the last
  `)`: the second field is `ppid` and the twentieth is the start time in
  clock ticks; `age_seconds` is `uptime_seconds` less the start time
  divided by 100, floored at 0;
- `cwd` is the target of the `<pid>/cwd` link as text, with a trailing
  ` (deleted)` removed;
- `command` is `<pid>/cmdline` split at NUL bytes, empty parts dropped,
  joined by single spaces;
- `ignores_term` is whether bit 14 (SIGTERM) is set in the hexadecimal
  `SigIgn:` value of `<pid>/status`.

An entry whose `stat` or `cwd` does not read, whose `stat` does not parse,
or whose `command` is empty is left out.

#### Scenario: Reading a process table
- **WHEN** `read_processes` reads a scratch folder holding `uptime` `5000.25 100.00\n` and, for pid 42, `stat` `42 (sh (x)) S 1 42 42 0 -1 4194304 0 0 0 0 0 0 0 0 20 0 1 0 100000 0 0`, `cmdline` `sh\0-c\0trap '' TERM; sleep 9\0`, `status` `Name:\tsh\nSigIgn:\t0000000000004000\n`, and a `cwd` link to `/tmp/osq-a (deleted)`, and for pid 7 only a `stat`, plus a folder `self`
- **THEN** it returns uptime 5000.25 and one process: pid 42, ppid 1, age 4000, cwd `/tmp/osq-a`, command `sh -c trap '' TERM; sleep 9`, ignoring TERM

#### Scenario: No process table
- **WHEN** `read_processes` reads a path that does not exist, and a folder without `uptime`
- **THEN** it returns `None` for each

### Requirement: Stray processes
`find_strays(table: &ProcessTable, rules: &StrayRules) -> Vec<Stray>` SHALL
be pure and return, in pid order, every process that osq started and that
outlived its run. `StrayRules::for_project(project_root, worktree_root,
home, temp_dir, recorded: BTreeSet<u64>, stale_seconds)` builds the rules:
`worktree_root` is the `vcs.worktreeRoot` setting, a leading `~/` replaced
by `home` and a relative path joined to `project_root`. A process is a
stray when all of these hold:

1. its `cwd`, compared by path components, is the worktree root or below
   it, is `<project_root>/target/tmp` or below it, is
   `<project_root>/openspec/changes` or below it, or is below `temp_dir`
   in a folder whose name starts with `osq-`;
2. its `age_seconds` is at least `stale_seconds`;
3. neither its pid nor any ancestor's is in `recorded`, where the
   ancestors are found by following `ppid` through the table until a pid
   of 0 or 1, a pid the table lacks, or a pid already seen.

A `Stray` holds the process's `pid`, `age_seconds`, `cwd`, `command` and
`ignores_term`.

#### Scenario: Which processes are strays
- **WHEN** `find_strays` runs with the project root `/p`, the worktree root setting `~/.osq/worktrees`, home `/h`, temp folder `/tmp`, recorded pids `{10}`, a stale age of 2700 seconds, and a table holding each row's process alone, plus pid 10 with ppid 1 and cwd `/p`
- **THEN** the row's process is a stray or not as given:

| Process | Stray |
|---|---|
| pid 20, ppid 1, age 2700, cwd `/h/.osq/worktrees/001-a` | yes |
| pid 20, ppid 1, age 9000, cwd `/p/target/tmp/verify_command/term-3` | yes |
| pid 20, ppid 1, age 9000, cwd `/p/openspec/changes/002-b` | yes |
| pid 20, ppid 1, age 9000, cwd `/tmp/osq-run-x/sub` | yes |
| pid 20, ppid 1, age 2699, cwd `/h/.osq/worktrees/001-a` | no |
| pid 20, ppid 10, age 9000, cwd `/h/.osq/worktrees/001-a` | no |
| pid 10, ppid 1, age 9000, cwd `/h/.osq/worktrees/001-a` | no |
| pid 20, ppid 1, age 9000, cwd `/p` | no |
| pid 20, ppid 1, age 9000, cwd `/p/src` | no |
| pid 20, ppid 1, age 9000, cwd `/tmp/other` | no |
| pid 20, ppid 1, age 9000, cwd `/tmp` | no |
| pid 20, ppid 1, age 9000, cwd `/h/.osq/worktrees-old` | no |

#### Scenario: A stray's child and a task's grandchild
- **WHEN** the table holds pid 10 (ppid 1, cwd `/p`), pid 30 (ppid 10, cwd `/p/target/tmp/a`), pid 31 (ppid 30, cwd `/p/target/tmp/a`), pid 40 (ppid 1, cwd `/p/target/tmp/b`) and pid 41 (ppid 40, cwd `/p/target/tmp/b`), all aged 9000, with the rules of "Which processes are strays"
- **THEN** `find_strays` returns pids 40 and 41, in that order

### Requirement: Stray check text
`StrayCheck`, an enum of `NotRun { proc_root: PathBuf }` and
`Found(Vec<Stray>)`, SHALL give the text doctor and the inbox print.
`stray_check(proc_root, rules)` returns `NotRun` when `read_processes`
returns `None`, else `Found` with `find_strays`. `doctor_line()` returns:

- for `NotRun`: `[warn] stray-processes: not run: <proc_root> is missing`;
- for `Found` with no stray: `None`;
- otherwise `[warn] stray-processes: <n> stray process: <entries>`, with
  `processes` for more than one, the entries joined by `; `, each
  `pid <pid>, <age>, <cwd>, <command> (kill <pid>)`, or `(kill -9 <pid>)`
  when the stray ignores TERM. `<command>` is cut to its first 60
  characters followed by `…` when it is longer. `<age>` is `<d>d <h>h`
  from one day on, `<h>h <m>m` from one hour on, and `<m>m` below.

`count()` returns the number of strays, 0 for `NotRun`.

#### Scenario: Stray check lines
- **WHEN** `doctor_line` runs on the row's check
- **THEN** it returns the row's line:

| Check | Line |
|---|---|
| `NotRun` for `/proc` | `[warn] stray-processes: not run: /proc is missing` |
| `Found` with no stray | none |
| `Found` with pid 9, age 237600, cwd `/tmp/osq-a`, command `sh -c trap '' TERM; echo started; for i in 1 2 3 4 5 6 7 8 9; do sleep 9; done`, ignoring TERM | `[warn] stray-processes: 1 stray process: pid 9, 2d 18h, /tmp/osq-a, sh -c trap '' TERM; echo started; for i in 1 2 3 4 5 6 7 8 9… (kill -9 9)` |
| `Found` with pid 9, age 3720, cwd `/w/1`, command `sleep 8`, and pid 12, age 59, cwd `/w/2`, command `cat` | `[warn] stray-processes: 2 stray processes: pid 9, 1h 2m, /w/1, sleep 8 (kill 9); pid 12, 0m, /w/2, cat (kill 12)` |

### Requirement: Process groups
The process runner of `osq-kernel-harnesses` SHALL start every program as
the leader of a new process group whose id is the program's pid, and every
`SIGTERM` and `SIGKILL` it sends, for a timeout, a stop after a line or a
stall, SHALL go to that whole group, as ADR 032 section 3 decides. When the
program exits, the runner SHALL send `SIGKILL` to its group once, so no
process the program started outlives the run. A group already gone is not
an error, and osq prints nothing about it.

#### Scenario: A group dies with its program
- **WHEN** `run_process` runs `/bin/sh -c` with each row's script in a new temporary folder, where the script starts a child shell that writes its pid to `child.pid` and ignores `SIGTERM`, using `sleep` in a counted loop of at most 10 seconds, with a `kill_grace` of 300 milliseconds and the row's timeout
- **THEN** the run returns in under 5 seconds with the row's timed-out flag, and within one more second no process with the pid in `child.pid` is alive:

| Script ends | Timeout | Timed out |
|---|---|---|
| by waiting in its own counted `sleep` loop | 300 ms | true |
| at once after starting the child | none | false |

#### Scenario: A group already gone is quiet
- **WHEN** a process of its own calls `run_process` with `/bin/sh -c 'exit 0'`
- **THEN** that process writes nothing to its stderr

### Requirement: Process stall
`run_process_watched(spec, watch, on_line)` in `osq-kernel-harnesses`
SHALL run one program as `run_process_until` does, with `watch` a
`ProcessWatch` holding `stall: Option<Duration>` and `record:
Option<PathBuf>`, deriving `Debug`, `Clone`, `Default`, `PartialEq` and
`Eq`. When `stall` is set and the program writes no stdout line for that
long, counted from its start and then from its last line, a blank line
included, the runner SHALL send `SIGTERM` to its group, then `SIGKILL`
when the program still runs `spec.kill_grace` later. The outcome's
`stalled` SHALL then be true and `timed_out` false, with the program's
exit code, or `1` when a signal ended it. A timeout that passes first
times the run out as before, and `stalled` stays false. Every other run
has `stalled` false. `run_process_until` SHALL behave as
`run_process_watched` with `ProcessWatch::default()`.

#### Scenario: Stalls by output
- **WHEN** `run_process_watched` runs `/bin/sh -c` with each row's script, every loop counted and ending within 10 seconds, with a `kill_grace` of 300 milliseconds, a stall of 500 milliseconds and the row's timeout
- **THEN** the outcome has the row's stalled and timed-out flags, and the run returns in under 5 seconds:

| Script | Timeout | Stalled | Timed out |
|---|---|---|---|
| `echo started; i=0; while [ $i -lt 100 ]; do sleep 0.1; i=$((i+1)); done` | none | true | false |
| `i=0; while [ $i -lt 10 ]; do echo tick; sleep 0.2; i=$((i+1)); done` | none | false | false |
| `echo started; i=0; while [ $i -lt 100 ]; do sleep 0.1; i=$((i+1)); done` | 200 ms | false | true |
| `trap '' TERM; echo started; i=0; while [ $i -lt 100 ]; do sleep 0.1; i=$((i+1)); done` | none | true | false |

### Requirement: Process records
When `watch.record` is set, the runner SHALL write the record file there
right after the program starts, through rust-storage `write_durable`,
creating its folder: the compact JSON object `{"pid":<pid>,"pgid":<pid>,
"startTicks":<ticks>}` and `\n`, where `<ticks>` is field 22 of
`/proc/<pid>/stat`, the process start time in clock ticks since boot, or
`null` when that file cannot be read. The runner SHALL remove the record
when the run ends, and a record it cannot write SHALL fail nothing.

`read_process_record(path: &Path) -> Option<ProcessRecord>` SHALL read
such a file, giving none for a missing or unreadable file or one that is
not such an object. `ProcessRecord` SHALL hold `pid: u32`, `pgid: u32` and
`start_ticks: Option<u64>`.

#### Scenario: Record while running
- **WHEN** `run_process_watched` runs `/bin/sh -c 'echo started; i=0; while [ $i -lt 20 ]; do sleep 0.1; i=$((i+1)); done'` with a record path under a new temporary folder, and a thread reads the record after the line `started` arrives
- **THEN** `read_process_record` gives a record whose `pid` and `pgid` both equal the program's pid and whose `start_ticks` is some, and after the run returns the record file is gone

#### Scenario: Record files
- **WHEN** `read_process_record` reads each row's file
- **THEN** it gives the row's result:

| File | Result |
|---|---|
| `{"pid":42,"pgid":42,"startTicks":9001}\n` | pid 42, pgid 42, start ticks 9001 |
| `{"pid":42,"pgid":40,"startTicks":null}\n` | pid 42, pgid 40, no start ticks |
| `{"pid":42}\n` | none |
| `not json\n` | none |
| missing | none |

### Requirement: Process record liveness
`process_record_alive(proc_root: &Path, record: &ProcessRecord) -> bool`
in `osq-kernel-harnesses` SHALL be true exactly when
`<proc_root>/<pid>/stat` reads and, when the record has start ticks, that
file's field 22 equals them, so a pid the system has given to another
process counts as gone. It reads the stat file as rust-harnesses "Process
table" does, and tests drive it with a fake proc root.

#### Scenario: Liveness by the proc table
- **WHEN** `process_record_alive` reads a fake proc root holding `42/stat` with start ticks `9001` for each row's record
- **THEN** it gives the row's result:

| Record | Alive |
|---|---|
| pid 42, start ticks 9001 | true |
| pid 42, start ticks 1234 | false |
| pid 42, no start ticks | true |
| pid 43, start ticks 9001 | false |

### Requirement: Pi stall
`PiHarness::start` SHALL run pi through `run_process_watched` with the
request's `stall` and `record`, as rust-runners "Supervision settings"
gives them. A stalled run SHALL give a `HarnessExit` with `timed_out`
true, `stalled` true and the error `stalled: no output for <n> seconds`,
with `<n>` the stall in whole seconds; every other exit has `stalled`
false.

#### Scenario: Stalled pi
- **WHEN** a pi harness runs the committed fake pi's `hang` mode, which writes nothing for up to 10 seconds, with a stall of 1 second and no timeout
- **THEN** `start` gives `timed_out` true, `stalled` true and the error `stalled: no output for 1 seconds`, in under 5 seconds

### Requirement: Process group stop
`stop_process_group(proc_root: &Path, record: &ProcessRecord, grace:
Duration) -> GroupStop` in `osq-kernel-harnesses` SHALL stop the process
group a record names, as the runner stops a group on a timeout:

1. When `process_record_alive(proc_root, record)` is false, it sends no
   signal and gives `GroupStop::Gone`.
2. Otherwise it sends `TERM` to the group `record.pgid`, the negative pid,
   as the runner's group signal does, and checks the record every 50
   milliseconds until it is no longer alive or `grace` has passed. A
   process whose `/proc/<pid>/stat` state, field 3, is `Z` counts as
   ended, since only its parent can reap it.
3. When it ended within `grace` it gives `GroupStop::Ended`; otherwise it
   sends `KILL` to the group and gives `GroupStop::Killed`.

`GroupStop` SHALL derive `Clone`, `Copy`, `Debug`, `PartialEq` and `Eq`.
The function signals nothing but the record's group.

#### Scenario: Stopping a recorded group
- **WHEN** a test starts the row's program in its own process group, waits until the program has written `ready`, builds its `ProcessRecord` with its pid as pid and pgid and its start ticks from `/proc/<pid>/stat`, and calls `stop_process_group` with `/proc` and the row's grace
- **THEN** it gives the row's result, and the program has exited within one second after the call returns:

| Program | Grace | Result |
|---|---|---|
| `/bin/sh -c ': > ready; i=0; while [ $i -lt 50 ]; do sleep 0.1; i=$((i+1)); done'` | 2 seconds | `GroupStop::Ended` |
| `/bin/sh -c 'trap "" TERM; : > ready; i=0; while [ $i -lt 50 ]; do sleep 0.1; i=$((i+1)); done'` | 300 milliseconds | `GroupStop::Killed` |

#### Scenario: A gone record is not signalled
- **WHEN** a test starts `/bin/sh -c 'exit 0'`, waits for it, and calls `stop_process_group` with `/proc`, a record of its pid with no start ticks, and 2 seconds
- **THEN** it gives `GroupStop::Gone` in under one second

### Requirement: Process follow
`follow_process(files: &ProcessFiles, record: &Path, limits: &FollowLimits,
on_line: &mut dyn FnMut(&str)) -> ProcessOutcome` in `osq-kernel-harnesses`
SHALL follow a program some earlier caller started with "Detached process",
reading only files, so a program outlives the osq that started it, as ADR
032 section 3 decides. `ProcessFiles` SHALL hold `stdout`, `stderr` and
`exit`, each a `PathBuf`, and `ProcessFiles::at(stem: &Path) -> ProcessFiles`
SHALL give the stem's text followed by `.jsonl`, `.stderr` and `.exit`.
`FollowLimits` SHALL hold `timeout: Option<Duration>`, `stall:
Option<Duration>`, `kill_grace: Duration` and `poll: Duration`.

It SHALL read the record with `read_process_record` once. The program has
ended when the record does not read, when `process_record_alive` with
`/proc` is false, or when its process is a zombie. Until then, every `poll`,
it reads the bytes `files.stdout` gained since its last read, from the
file's start on the first read. Each complete line, without its newline,
resets the stall clock, and each one that is not blank is given to
`on_line`. Once the program has ended it reads the rest, gives a last line
that has no newline the same way, and returns.

- The timeout counts from the record file's modified time, or from the call
  when the record file is missing. When it passes while the program runs,
  the follow sends `SIGTERM` to the recorded group, then `SIGKILL` after
  `kill_grace` to a group still alive, and the outcome is timed out.
- The stall counts from the later of that start and `files.stdout`'s
  modified time, then from each line. When it passes while the program
  runs, the group is stopped the same way and the outcome is stalled. A
  timeout that passes first wins, as "Process stall" says.
- A group is signalled only for a program this call saw running. When such
  a program ends, the follow sends `SIGKILL` to its group once, as "Process
  groups" says. A record whose program had already ended when the call
  began is never signalled, since its group id may name another group by
  then.

The outcome's `exit_code` SHALL be the integer on the first line of
`files.exit` when that file ends with a newline; without one it is 124 for
a timed-out run and 1 otherwise, as "Process runner" maps a program a
signal ended. `stderr` is `files.stderr`'s text, empty when the file is
missing. The follow SHALL remove the record file before it returns, and a
file it cannot read or remove SHALL fail nothing.

#### Scenario: Follow reads an ended program's files
- **WHEN** a test writes the row's files under a new temporary folder, with a record naming the pid of a `/bin/sh -c 'exit 0'` it has waited for, and calls `follow_process` with no timeout, no stall and a poll of 20 milliseconds
- **THEN** the lines, exit code and stderr are the row's, `timed_out` and `stalled` are false, the record file is gone, and the call returns in under 2 seconds:

| `stdout` file | `exit` file | `stderr` file | Record file | Lines | Exit code | `stderr` |
|---|---|---|---|---|---|---|
| `a\n\nb` | `0\n` | `warn\n` | written | `a`, `b` | 0 | `warn\n` |
| `a\n` | missing | missing | written | `a` | 1 | empty |
| `a\n` | `7` | missing | missing | `a` | 1 | empty |
| missing | `3\n` | missing | written | none | 3 | empty |

#### Scenario: Follow waits for a running program
- **WHEN** a test starts `/bin/sh -c 'sleep 0.5; echo late; printf "0\n" > exit'` in its own process group in a new temporary folder with its stdout going to the `stdout` file, writes its record with its start ticks from `/proc/<pid>/stat`, and calls `follow_process` with `exit` as the exit file, no timeout, no stall, a `kill_grace` of 300 milliseconds and a poll of 20 milliseconds
- **THEN** `on_line` receives `late`, the exit code is 0, the call takes at least 300 milliseconds and under 5 seconds, and the record file is gone

#### Scenario: Follow limits
- **WHEN** a test starts `/bin/sh -c 'i=0; while [ $i -lt 50 ]; do sleep 0.1; i=$((i+1)); done'` in its own process group with its stdout going to the `stdout` file, writes its record with its start ticks, sets the record file's modified time as the row says, and calls `follow_process` with the row's limits, a `kill_grace` of 300 milliseconds and a poll of 20 milliseconds
- **THEN** the outcome is the row's, the call returns in under 3 seconds, and the program has exited within one more second:

| Record file's modified time | Timeout | Stall | Timed out | Stalled | Exit code |
|---|---|---|---|---|---|
| now | 300 ms | none | true | false | 124 |
| 10 seconds ago | 9 seconds | none | true | false | 124 |
| now | none | 300 ms | false | true | 1 |
| now | 5 seconds | 300 ms | false | true | 1 |

#### Scenario: An ended record's group is never signalled
- **WHEN** a test starts the "Follow limits" program in its own process group, writes a record whose `pid` is that of a `/bin/sh -c 'exit 0'` it has waited for, with no start ticks, and whose `pgid` is the running program's pid, and calls `follow_process` with a timeout of 100 milliseconds
- **THEN** the call returns in under 2 seconds with `timed_out` false, and the program is still running; the test then stops it

### Requirement: Detached process
`run_process_detached(spec: &ProcessSpec, files: &ProcessFiles, watch:
&ProcessWatch, poll: Duration, on_line: &mut dyn FnMut(&str)) ->
Result<ProcessOutcome, ProcessError>` in `osq-kernel-harnesses` SHALL run
one program whose output goes to files instead of pipes, so the program
keeps running when its caller dies.

It SHALL first find the program: `spec.program` as it is, relative to
`spec.cwd`, when it holds a `/`, and otherwise the first `<folder>/<program>`
over the folders of `PATH` in `spec.env`. A program that is not a file with
an execute bit, or a missing `PATH`, gives `ProcessError::Spawn` with the
program and the message `program not found`, and starts nothing.

It SHALL then create the files' folders, create or empty `files.stdout` and
`files.stderr`, remove an old `files.exit`, and start `/bin/sh -c '"$@";
printf "%s\n" "$?" > "$0"'` with `files.exit`, the found program and
`spec.args` as its arguments: in `spec.cwd`, with only `spec.env`, with no
stdin, with stdout and stderr going to those two files, and as the leader
of a new process group as "Process groups" says. The shell writes the
program's exit code to `files.exit` when the program ends. A shell that
cannot be started gives `ProcessError::Spawn`.

When `watch.record` is set it SHALL write the shell's record there as
"Process records" says. It SHALL then follow the program exactly as
"Process follow" says, with `spec.timeout` counted from the start,
`watch.stall`, `spec.kill_grace` and `poll`, give the same outcome, reap
its child, and remove the record.

#### Scenario: Detached output goes to files
- **WHEN** `run_process_detached` runs `/bin/sh` with the arguments `-c` and `echo one; echo; echo two; echo err >&2; exit 3` in a new temporary folder, with files at the stem `out/1` under it, a record path under it, no timeout, no stall and a poll of 20 milliseconds
- **THEN** `on_line` receives `one` and `two`, the outcome has exit code 3, `timed_out` false, `stalled` false and `stderr` `err\n`, `out/1.jsonl` holds `one\n\ntwo\n`, `out/1.exit` holds `3\n`, and the record file is gone

#### Scenario: Detached limits
- **WHEN** `run_process_detached` runs `/bin/sh -c 'i=0; while [ $i -lt 50 ]; do sleep 0.1; i=$((i+1)); done'` with the row's timeout and stall, a `kill_grace` of 300 milliseconds and a poll of 20 milliseconds
- **THEN** the outcome is the row's, the run returns in under 3 seconds, and the exit file does not exist:

| Timeout | Stall | Timed out | Stalled | Exit code |
|---|---|---|---|---|
| 300 ms | none | true | false | 124 |
| none | 300 ms | false | true | 1 |

#### Scenario: Detached record while running
- **WHEN** `run_process_detached` runs `/bin/sh -c 'echo started; i=0; while [ $i -lt 10 ]; do sleep 0.1; i=$((i+1)); done'` with a record path, and `on_line` reads the record when `started` arrives
- **THEN** `read_process_record` gives a record whose `pid` and `pgid` are equal and whose `start_ticks` is some, `process_record_alive` with `/proc` is true for it, and after the run returns the record file is gone

#### Scenario: Detached program not found
- **WHEN** `run_process_detached` runs each row's program with the row's `PATH` in `spec.env`
- **THEN** it gives `ProcessError::Spawn` with that program and the message `program not found`, and the stdout file does not exist:

| Program | `PATH` |
|---|---|
| `no-such-osq-program` | `/usr/bin:/bin` |
| `sh` | not set |
| `./missing.sh` | `/usr/bin:/bin` |

#### Scenario: Detached program found on the path
- **WHEN** `run_process_detached` runs the program `sh` with the arguments `-c` and `echo found`, with `PATH` `/usr/bin:/bin` in `spec.env`
- **THEN** `on_line` receives `found` and the exit code is 0

### Requirement: Recorded verify
`run_verify_recorded(request: &VerifyRequest, record: &Path) ->
Result<VerifyOutcome, ProcessError>` in `osq-kernel-harnesses` SHALL behave
as `run_verify` and also write the shell's process record at `record` right
after the shell starts, as "Process records" writes one, and remove it when
the run ends, so the loop can stop a verify whose osq died (rust-loop
"Stray groups"). `run_verify` SHALL keep writing no record.

#### Scenario: Verify record while running
- **WHEN** `run_verify_recorded` runs the command `i=0; while [ $i -lt 100 ] && [ ! -s "$RECORD" ]; do sleep 0.1; i=$((i+1)); done; cat "$RECORD"` with `RECORD` in `extra_env` set to the record path, under a new temporary folder
- **THEN** the outcome has exit code 0 and its output is one JSON object whose `pid` and `pgid` are equal and whose `startTicks` is a number, and after the run returns the record file is gone

#### Scenario: Verify without a record
- **WHEN** `run_verify` runs `echo ok` in a new temporary folder
- **THEN** the outcome's output is `ok\n` and the folder holds no file

### Requirement: Pi output files
`PiHarness::start` SHALL act on the request's `output` and `adopt`, as
rust-runners "Output and adoption settings" gives them. Without `output` it
runs pi through pipes as before.

- With `output` and `adopt` false, it SHALL run pi through
  `run_process_detached` with `ProcessFiles::at(output)`, the request's
  `stall` and `record`, and the harness's output poll.
- With `output` and `adopt` true, it SHALL start no program and follow the
  recorded one through `follow_process` with those files, the request's
  `record`, and `FollowLimits` of the request's `timeout` and `stall`, the
  harness's kill grace and its output poll. A request with `adopt` true and
  no `output` or no `record` SHALL give a `StartError` with the message
  `cannot adopt without output files and a process record`.

Either way every line is translated, a settled pi's group is stopped, and
the exit, the stalled error and the failure text are built exactly as for a
piped start. With `adopt` true a settled pi's group is signalled only while
`process_record_alive` holds for its record, so an ended program's group id
is never signalled. The output poll SHALL be `config.timeouts.output_poll` for
`PiHarness::from_config` and `Timeouts::default().output_poll` for
`PiHarness::new`.

#### Scenario: Pi writes to files
- **WHEN** a pi harness runs the committed fake pi's row mode twice in fresh temporary folders, once without `output` and once with `output` set to `out/1` under the folder
- **THEN** both starts give the same events and the same `HarnessExit`, and after the second `out/1.jsonl` holds every line the fake pi wrote to stdout:

| Mode |
|---|
| `settle` |
| `settled-with-stderr` |
| `missing-key` |
| `fail` |

#### Scenario: Adopted pi reads the files
- **WHEN** a test copies `tests/fixtures/pi/pi-run.jsonl` to `out/1.jsonl` in a new temporary folder, writes `0\n` to `out/1.exit` and a record naming a pid that has exited, and a pi harness whose program is `no-such-osq-program` starts a request with `output` `out/1`, that record and `adopt` true
- **THEN** the start gives the events `pi_line_events` gives for those lines in order and an exit with code 0, and the record file is gone

#### Scenario: Adoption needs files and a record
- **WHEN** a pi harness starts a request with `adopt` true and the row's fields
- **THEN** it gives a `StartError` with the message `cannot adopt without output files and a process record`:

| `output` | `record` |
|---|---|
| none | some |
| some | none |

### Requirement: Opencode arguments
`opencode_args(settings: &OpencodeSettings, model: Option<&str>, prompt:
&str) -> Vec<String>` in `osq-kernel-harnesses` SHALL return opencode 2's
arguments for one headless task run: `run`, `prompt` as one argument,
`--standalone`, `--agent`, the settings' agent, `--auto`, `--format` and
`json`, then `--model` and the model argument when `model` is set and not
blank after trimming.

`OpencodeSettings` SHALL hold `agent: String` and `variant:
Option<String>` and derive `Debug`, `Clone`, `PartialEq` and `Eq`. The
model argument is the trimmed model followed by `#` and the trimmed
variant. It is the trimmed model alone when the variant is unset or blank,
or when the model already holds a `#`.

No `--file` argument is given. TypeScript attaches the task, the proposal
and whole living specs; the executor prompt already names each file, and
the executor reads only what it needs, as it does on pi.

#### Scenario: Arguments for opencode settings
- **WHEN** `opencode_args` builds the arguments for the agent `osq-coder`, the prompt `Do task 1.\nThen exit.` and each row's model and variant
- **THEN** it returns `run`, the prompt, `--standalone`, `--agent`, `osq-coder`, `--auto`, `--format`, `json` and then the row's arguments:

| Model | Variant | Arguments after the base |
|---|---|---|
| none | none | none |
| none | `high` | none |
| `   ` | `high` | none |
| ` opencode-go/deepseek-v4.1-flash ` | none | `--model`, `opencode-go/deepseek-v4.1-flash` |
| `opencode-go/deepseek-v4.1-flash` | ` high ` | `--model`, `opencode-go/deepseek-v4.1-flash#high` |
| `a/b` | `  ` | `--model`, `a/b` |
| `a/b#low` | `high` | `--model`, `a/b#low` |

### Requirement: Opencode binary
`resolve_opencode_binary(setting: Option<&str>, env: &BTreeMap<String,
String>) -> String` in `osq-kernel-harnesses` SHALL give the trimmed
`OPENCODE_PATH` of `env` when it is set and not blank, else the trimmed
`setting` when it is set and not blank, else `opencode`, the order
TypeScript's `resolveOpencodeBinary` uses.

#### Scenario: Opencode binary order
- **WHEN** `resolve_opencode_binary` runs with each row's setting and `OPENCODE_PATH`
- **THEN** it gives the row's program:

| Setting | `OPENCODE_PATH` | Program |
|---|---|---|
| none | not set | `opencode` |
| ` /opt/opencode ` | not set | `/opt/opencode` |
| `/opt/opencode` | ` /env/opencode ` | `/env/opencode` |
| `/opt/opencode` | `  ` | `/opt/opencode` |
| ` ` | not set | `opencode` |

### Requirement: Opencode stream events
`opencode_line_events(line: &str, project_root: &str, state: &mut
OpencodeStreamState) -> Vec<Event>` in `osq-kernel-harnesses` SHALL turn
one line of the stdout of opencode 2's `run --format json` into core
`Event`s, in order and without timestamps. A field counts below only when
it has the named JSON kind; a string counts only when it is not empty. A
line that is blank, is not JSON or is not a JSON object gives nothing.

`state` is an `OpencodeStreamState`, created with `Default`. Every line
with a string `sessionID` SHALL set `session_id() -> Option<&str>` to it.

- `tool_use` with a string `part.tool` SHALL give one `Tool` with that
  tool and a summary of the object `part.state.input`. For `read`, `edit`
  and `write` the summary is the input's `path`, else its `filePath`; for
  `glob` and `grep` its `pattern`, else its `path`; for `shell` and `bash`
  its `command`; for any other tool the input as compact JSON, or `{}`
  without one. A missing field gives an empty summary. The project root is
  stripped as pi's summaries strip it, and every summary but that of
  `read`, `edit` and `write` is then cut to its first 60 characters.
- After that `Tool`, an `edit` or `write` whose `part.state.status` is
  `completed` and whose input has a path SHALL give one `FileChanged` with
  the path relative to the project root, as pi's events give it.
- `step_finish` with an object `part.tokens` SHALL give one `Tokens`:
  `promptTokens` from `input`, `candidateTokens` from `output`,
  `totalTokens` their sum, `cachedTokens` the sum of `cache.read` and
  `cache.write`, `reasoningTokens` from `reasoning`, each 0 when it is
  missing, `cost` from `part.cost` as written, absent when it is not a
  number, and no provider or model. The state adds them up.
- `text` with a string `part.text` SHALL give one `Text`.
- `error` with an object `error` SHALL set `error() -> Option<&str>` to
  its string `message`. When its `type` is `provider.quota`, or its
  `message` holds one of the account-limit texts "Pi usage limit" lists,
  it SHALL also give one `UsageLimit` with the message as `error` and no
  `resetsAt`.
- Any other line gives no event.

This differs from TypeScript's `processOpencodeStdoutLine` where opencode
2 does: its shell tool is named `shell`, and a completed edit names its
file.

#### Scenario: Captured opencode run
- **WHEN** `opencode_line_events` reads the lines of `crates/kernel/harnesses/tests/fixtures/opencode/opencode-run.jsonl`, captured from opencode 2.0.18, in order with the project root `/work/project` and one state
- **THEN** it gives these events in this order, and `session_id()` is `ses_d5ff54c3affepaTaHwA9dD2ftk`:

| Event | Fields |
|---|---|
| `Tool` | `read`, summary `a.txt` |
| `Tokens` | prompt 9414, candidate 38, total 9452, cached 256, reasoning 1, cost 0.001436268 |
| `Tool` | `write`, summary `b.txt` |
| `FileChanged` | `b.txt` |
| `Tokens` | prompt 262, candidate 54, total 316, cached 9472, reasoning 1, cost 0.00010071599999999999 |
| `Tool` | `edit`, summary `b.txt` |
| `FileChanged` | `b.txt` |
| `Tokens` | prompt 334, candidate 72, total 406, cached 9472, reasoning 1, cost 0.000122316 |
| `Tool` | `shell`, summary `ls` |
| `Tokens` | prompt 168, candidate 37, total 205, cached 9728, reasoning 1, cost 0.000077184 |
| `Text` | ``Done. `b.txt` now contains "bye".`` |

#### Scenario: Opencode lines at the edges
- **WHEN** `opencode_line_events` reads each row's line with the project root `/work/project` and a fresh state
- **THEN** it gives the row's events, and `error()` is the row's error:

| Line | Events | `error()` |
|---|---|---|
| `   ` | none | none |
| `not json` | none | none |
| `[1]` | none | none |
| `{"type":"step_start","part":{}}` | none | none |
| `{"type":"tool_use","part":{"tool":"edit","state":{"status":"error","input":{"path":"a.txt"}}}}` | `Tool` `edit` with summary `a.txt` | none |
| `{"type":"tool_use","part":{"tool":"write","state":{"status":"completed","input":{"filePath":"/work/project/src/a.rs"}}}}` | `Tool` `write` with summary `src/a.rs`, `FileChanged` `src/a.rs` | none |
| `{"type":"tool_use","part":{"tool":"write","state":{"status":"completed","input":{}}}}` | `Tool` `write` with an empty summary | none |
| `{"type":"tool_use","part":{"tool":"read","state":{"status":"completed","input":{"path":"a.txt"}}}}` | `Tool` `read` with summary `a.txt` | none |
| `{"type":"tool_use","part":{"tool":"grep","state":{"input":{"pattern":"fn main","path":"src"}}}}` | `Tool` `grep` with summary `fn main` | none |
| `{"type":"tool_use","part":{"tool":"glob","state":{"input":{"path":"src"}}}}` | `Tool` `glob` with summary `src` | none |
| `{"type":"tool_use","part":{"tool":"bash","state":{"input":{"command":"cat /work/project/a.txt"}}}}` | `Tool` `bash` with summary `cat a.txt` | none |
| `{"type":"tool_use","part":{"tool":"todo","state":{"input":{"n":1}}}}` | `Tool` `todo` with summary `{"n":1}` | none |
| `{"type":"tool_use","part":{"tool":"todo"}}` | `Tool` `todo` with summary `{}` | none |
| `{"type":"tool_use","part":{"state":{}}}` | none | none |
| `{"type":"step_finish","part":{"tokens":{"input":3,"cache":{"read":2,"write":5}}}}` | `Tokens` with prompt 3, candidate 0, total 3, cached 7, reasoning 0 and no cost | none |
| `{"type":"step_finish","part":{}}` | none | none |
| `{"type":"text","part":{"text":""}}` | none | none |
| `{"type":"error","error":{"type":"provider.quota","message":"Monthly quota exceeded"}}` | `UsageLimit` with `error` `Monthly quota exceeded` | `Monthly quota exceeded` |
| `{"type":"error","error":{"type":"provider.quota"}}` | `UsageLimit` with no `error` | none |
| `{"type":"error","error":{"type":"unknown","message":"GoUsageLimitError: wait"}}` | `UsageLimit` with `error` `GoUsageLimitError: wait` | `GoUsageLimitError: wait` |
| `{"type":"error","error":{"type":"unknown","message":"Agent not found: \"x\""}}` | none | `Agent not found: "x"` |

#### Scenario: Long opencode summaries
- **WHEN** `opencode_line_events` reads a `tool_use` line whose tool is the row's and whose summary field holds 70 `a` characters
- **THEN** the summary has the row's length:

| Tool | Field | Characters |
|---|---|---|
| `read` | `path` | 70 |
| `shell` | `command` | 60 |
| `grep` | `pattern` | 60 |

### Requirement: Opencode session remainder
opencode exits before it writes the last step's `step_finish` line, so its
stream misses that step's tokens. `opencode_session_remainder(export: &str,
state: &OpencodeStreamState) -> Option<TokensData>` in
`osq-kernel-harnesses` SHALL read the JSON that `opencode session export`
prints and give what the session holds beyond what the state added up. The
session's counts are `info.tokens.input`, `output`, `reasoning`,
`cache.read` plus `cache.write`, and `info.cost`, each 0 when missing.

Each count of the result SHALL be the session's less the state's, never
below 0, `totalTokens` the sum of its prompt and candidate tokens, `cost`
the difference of the costs, never below 0, and no provider or model. It
SHALL be `None` when the text is not a JSON object with an object `info`,
and when no token count is left.

#### Scenario: Remainder of the captured session
- **WHEN** a test reads the lines of `opencode-run.jsonl` into one state and calls `opencode_session_remainder` with the text of `opencode-export.json`, captured from the same session, both under `crates/kernel/harnesses/tests/fixtures/opencode/`
- **THEN** it gives prompt 781, candidate 25, total 806, cached 9728, reasoning 1 and a cost within 0.000000000001 of 0.000133084

#### Scenario: Remainders at the edges
- **WHEN** a state has read `{"type":"step_finish","part":{"cost":0.5,"tokens":{"input":10,"output":2,"reasoning":1,"cache":{"read":4,"write":0}}}}` and `opencode_session_remainder` reads each row's export
- **THEN** it gives the row's result:

| Export | Result |
|---|---|
| `{"info":{"cost":0.75,"tokens":{"input":15,"output":3,"reasoning":1,"cache":{"read":4,"write":2}}}}` | prompt 5, candidate 1, total 6, cached 2, reasoning 0, cost 0.25 |
| `{"info":{"cost":0.25,"tokens":{"input":4,"output":3,"reasoning":0,"cache":{"read":1,"write":0}}}}` | prompt 0, candidate 1, total 1, cached 0, reasoning 0, cost 0 |
| `{"info":{"cost":0.5,"tokens":{"input":10,"output":2,"reasoning":1,"cache":{"read":4,"write":0}}}}` | none |
| `{"info":{"cost":0.75}}` | none |
| `{"info":[]}` | none |
| `{}` | none |
| `not json` | none |

### Requirement: Opencode harness
`OpencodeHarness` in `osq-kernel-harnesses` SHALL implement the runners
kernel's `Harness` port for opencode. `OpencodeHarness::new(bin: String,
settings: OpencodeSettings, kill_grace: Duration, export_timeout:
Duration)` builds one with `Timeouts::default().output_poll`.
`OpencodeHarness::from_config(config: &Config, env: &BTreeMap<String,
String>)` SHALL build one from `resolve_opencode_binary` of
`config.opencode.bin`, `config.opencode`'s agent and variant, and
`config.timeouts`' `harness_kill_grace`, `harness_preflight` as the export
timeout, and `output_poll`. It SHALL derive `Debug`, `Clone`, `PartialEq`
and `Eq`.

- `agent_env()` SHALL return, in this order, the names TypeScript's
  `HARNESS_AGENT_ENV.opencode` lists: `OPENCODE_CONFIG`,
  `OPENCODE_CONFIG_DIR`, `OPENCODE_API_KEY`, `ANTHROPIC_API_KEY`,
  `OPENAI_API_KEY`, `DEEPSEEK_API_KEY`, `OPENROUTER_API_KEY`,
  `GEMINI_API_KEY`, `GOOGLE_GENERATIVE_AI_API_KEY`, `GROQ_API_KEY`,
  `XAI_API_KEY` and `MISTRAL_API_KEY`.
- `harness_version()` SHALL return `None`, since no preflight runs.
- `start(request, on_event)` SHALL run the program with `opencode_args` of
  the settings and the request's `model` and `prompt`, in the request's
  `cwd`, with exactly the request's `env` (ADR 007). It acts on the
  request's `timeout`, `stall`, `record`, `output` and `adopt` as "Pi
  stall" and "Pi output files" say for pi, with the same errors, but stops
  no settled program: opencode exits by itself.
- Each stdout line SHALL go through `opencode_line_events` with the
  request's `cwd` as the project root and one new state per start, and
  each event SHALL reach `on_event` as it arrives.
- After the program ended, when the state has a session id, `start` SHALL
  run `<bin> session export --standalone <session id>` once in the same
  `cwd` and `env` with the export timeout, and give the `Tokens` event of
  `opencode_session_remainder` of its stdout, when there is one, as the
  last event. An export that cannot start, times out or exits with another
  code than 0 SHALL give no event and change nothing else.
- The `HarnessExit` SHALL hold the program's exit code, `timed_out` and
  `stalled` as pi's does for a start that did not settle. Its `error` SHALL
  be the stall text for a stalled run; else absent for exit code 0; else
  `Task execution timed out` for a timeout; else the state's `error()`;
  else stderr when it is not blank; else absent.

#### Scenario: Opencode tasks with a fake opencode
- **WHEN** an `OpencodeHarness` whose program is `crates/kernel/harnesses/tests/fixtures/fake-opencode/run.sh`, run in place, with the agent `osq-coder`, the variant `high`, a `kill_grace` of 300 milliseconds and an export timeout of 5 seconds starts a request with a new temporary folder as `cwd`, the prompt `Do task 1.`, the model `m-role`, the row's timeout and stall and exactly the variable `FAKE_OPENCODE_MODE=<row's mode>`; the fake writes the arguments of a `run` call one per line to `args.txt` and those of a `session` call to `export-args.txt` in its working directory; for `run` it prints `opencode-run.jsonl` in `work` and `export-fails`, prints `{"type":"error","sessionID":"s1","error":{"type":"provider.quota","message":"Monthly quota exceeded"}}` and exits 1 in `quota`, prints `{"type":"error","sessionID":"s1","error":{"type":"unknown","message":"Agent not found: \"osq-coder\""}}`, writes `noise` to stderr and exits 1 in `no-agent`, writes `boom` to stderr and exits 2 in `fail`, and writes nothing for up to 10 seconds in `hang`; for `session` it prints `opencode-export.json` in `work` and exits 1 in every other mode
- **THEN** each start returns in under 5 seconds with the row's exit, events and error, where "captured" stands for the events of "Captured opencode run" and "remainder" for the `Tokens` of "Remainder of the captured session":

| Mode | Timeout | Stall | Exit code | Timed out | Stalled | Events | `error` | `export-args.txt` |
|---|---|---|---|---|---|---|---|---|
| `work` | none | none | 0 | false | false | captured, then remainder | none | `session`, `export`, `--standalone`, `ses_d5ff54c3affepaTaHwA9dD2ftk` |
| `export-fails` | none | none | 0 | false | false | captured | none | `session`, `export`, `--standalone`, `ses_d5ff54c3affepaTaHwA9dD2ftk` |
| `quota` | none | none | 1 | false | false | `UsageLimit` with `error` `Monthly quota exceeded` | `Monthly quota exceeded` | `session`, `export`, `--standalone`, `s1` |
| `no-agent` | none | none | 1 | false | false | none | `Agent not found: "osq-coder"` | `session`, `export`, `--standalone`, `s1` |
| `fail` | none | none | 2 | false | false | none | `boom\n` | missing |
| `hang` | 300 ms | none | 124 | true | false | none | `Task execution timed out` | missing |
| `hang` | none | 1 second | 1 | true | true | none | `stalled: no output for 1 seconds` | missing |

- **AND** in the `work` row `args.txt` holds `opencode_args` for those settings, the model `m-role` and the prompt `Do task 1.`

#### Scenario: Opencode harness that cannot start
- **WHEN** an `OpencodeHarness` with the program `/nonexistent/opencode` starts a request
- **THEN** it returns a `StartError` whose message starts `cannot start /nonexistent/opencode: `, and `on_event` is never called

#### Scenario: Opencode agent names
- **WHEN** `agent_env()` and `harness_version()` are read from an `OpencodeHarness`
- **THEN** they return the 12 names above in that order and `None`

#### Scenario: Opencode harness built from osq.toml
- **WHEN** `OpencodeHarness::from_config` runs with `parse_config` of the row's text and the row's `OPENCODE_PATH`
- **THEN** it equals `OpencodeHarness::new` with the row's program, agent, variant, kill grace and export timeout:

| Text | `OPENCODE_PATH` | Program | Agent | Variant | Kill grace | Export timeout |
|---|---|---|---|---|---|---|
| empty | not set | `opencode` | `osq-coder` | none | 5000 ms | 10 s |
| `[opencode]\nbin = "/opt/opencode"\nagent = "mine"\nvariant = "high"` | not set | `/opt/opencode` | `mine` | `high` | 5000 ms | 10 s |
| `[opencode]\nbin = "/opt/opencode"\n[timeouts]\nharnessKillGracePeriodMs = 300\nharnessPreflightSeconds = 3` | `/env/opencode` | `/env/opencode` | `osq-coder` | none | 300 ms | 3 s |

#### Scenario: Opencode writes to files
- **WHEN** an opencode harness runs the fake opencode's row mode twice in fresh temporary folders, once without `output` and once with `output` set to `out/1` under the folder
- **THEN** both starts give the same events and the same `HarnessExit`, and after the second `out/1.jsonl` holds every line the fake's `run` call wrote to stdout:

| Mode |
|---|
| `work` |
| `no-agent` |
| `fail` |

#### Scenario: Adopted opencode reads the files
- **WHEN** a test copies `opencode-run.jsonl` to `out/1.jsonl` in a new temporary folder, writes `0\n` to `out/1.exit` and a record naming a pid that has exited, and the fake opencode's harness in the mode `work` starts a request with `output` `out/1`, that record and `adopt` true
- **THEN** the start gives the events of "Captured opencode run" and then the remainder, an exit with code 0, no `args.txt`, and the record file is gone

#### Scenario: Opencode adoption needs files and a record
- **WHEN** an opencode harness starts a request with `adopt` true and the row's fields
- **THEN** it gives a `StartError` with the message `cannot adopt without output files and a process record`:

| `output` | `record` |
|---|---|
| none | some |
| some | none |

#### Scenario: Real opencode run
- **WHEN** the test `crates/kernel/harnesses/tests/real_opencode_run.rs`, marked ignored, runs with the variable `OSQ_OPENCODE_INTEGRATION` set to `1`, and starts an `OpencodeHarness` with `resolve_opencode_binary(None, <the test's environment>)`, opencode's own agent `build`, no variant, the model from `OSQ_OPENCODE_MODEL` when set, a `kill_grace` of 5 seconds and an export timeout of 10 seconds, in a new temporary folder, with the prompt `Reply with the word done and nothing else.`, a timeout of 300 seconds, and the environment `role_env` builds for the agent role from the test's environment and the harness's `agent_env()`
- **THEN** the start exits 0 and gives at least one `Text` and one `Tokens` event; without `OSQ_OPENCODE_INTEGRATION` set to `1` the test returns at once and passes

### Requirement: Claude arguments
`claude_args(sandbox: bool, bare: bool, model: Option<&str>, prompt: &str) ->
Vec<String>` in `osq-kernel-harnesses` SHALL return Claude Code's arguments for
one headless run, as TypeScript's `buildClaudeArgs` gives them: `-p`,
`--output-format`, `stream-json`, `--verbose`, `--no-session-persistence`,
`--permission-mode`, `dontAsk`, `--tools`, `Bash,Read,Edit,Write,Glob,Grep`,
`--allowedTools`, `Bash`, `Read`, `Edit(./**)`, `Write(./**)`, `Glob`, `Grep`,
`--disallowedTools`, `Bash(git:*)`, `Bash(curl:*)`, `Bash(wget:*)`,
`Bash(ssh:*)`, `Bash(scp:*)`, `Bash(sudo:*)`, `--strict-mcp-config`,
`--disable-slash-commands`, `--setting-sources`, an empty argument,
`--settings` and the settings; then `--model` and the trimmed model when it is
set and not blank; then `--bare` when `bare`; then `--` and the prompt as one
argument. So a run writes files only in its folder, never runs git, and reads
none of the person's own settings, commands or MCP servers.

The settings are `{"autoMemoryEnabled":false}`. With `sandbox` they also hold
`"sandbox":{"enabled":true,"failIfUnavailable":true,"autoAllowBashIfSandboxed":true,"allowUnsandboxedCommands":false,"network":{"allowedDomains":[],"strictAllowlist":true}}`.

#### Scenario: Arguments for Claude Code
- **WHEN** `claude_args` builds the arguments for the prompt `Do task 1.\nThen exit.` and the row
- **THEN** it returns the arguments above up to `--settings`, the row's, `--` and the prompt:

| Sandbox | Bare | Model | After `--settings` |
|---|---|---|---|
| no | no | none | the plain settings |
| yes | no | none | the settings with the sandbox |
| no | no | `   ` | the plain settings |
| no | no | ` claude-sonnet-5-6 ` | the plain settings, `--model`, `claude-sonnet-5-6` |
| no | yes | none | the plain settings, `--bare` |
| yes | yes | `m` | the settings with the sandbox, `--model`, `m`, `--bare` |

### Requirement: Claude binary
`resolve_claude_binary(setting: Option<&str>) -> String` in
`osq-kernel-harnesses` SHALL give the trimmed setting when it is set and not
blank, and `claude` otherwise.

#### Scenario: Claude binary choice
- **WHEN** `resolve_claude_binary` runs with no setting, ` /opt/claude ` and a blank one
- **THEN** it gives `claude`, `/opt/claude` and `claude`

### Requirement: Claude stream events
`claude_line_events(line: &str, project_root: &str, state: &mut
ClaudeStreamState) -> Vec<Event>` in `osq-kernel-harnesses` SHALL turn one line
of Claude Code's `stream-json` output into core `Event`s, in order and without
timestamps. A string counts only when it is not empty. A line that is no JSON
object gives nothing.

- `assistant` SHALL give, for each block of `message.content`, one `Text` for a
  `text` block with a `text`, and one `Tool` for a `tool_use` block with a
  `name`. The summary is `file_path` of the input for `Read`, `Edit` and
  `Write`, `command` for `Bash`, `pattern` for `Glob` and `Grep`, and for
  another tool the input as compact JSON, or `{}` without one. The project root
  is stripped as pi's summaries strip it, and every summary but that of the
  three file tools is cut to its first 60 characters.
- `user` SHALL give one `FileChanged`, with the path relative to the project
  root, for each answer without `is_error` to an `Edit` or `Write` that named a
  `file_path`, once.
- `result` SHALL give one `Tokens` for each model of `modelUsage`:
  `promptTokens` the sum of `inputTokens`, `cacheReadInputTokens` and
  `cacheCreationInputTokens`, `candidateTokens` from `outputTokens`,
  `totalTokens` their sum, `cachedTokens` from `cacheReadInputTokens`, each 0
  when it is missing, `reasoningTokens` from `thinkingTokens` and `cost` from
  `costUSD` when they are there, and the `model`. With `is_error` it SHALL set
  `error() -> Option<&str>` to its `result`, or without one to
  `Claude Code result: <subtype>`.
- `rate_limit_event` whose `rate_limit_info.status` is `rejected` SHALL give one
  `UsageLimit` with `resetsAt` from its seconds, when there are any, and no
  `error`.
- Any other line gives no event.

#### Scenario: Captured Claude Code run
- **WHEN** `claude_line_events` reads the lines of `crates/kernel/harnesses/tests/fixtures/claude/claude-run.jsonl`, captured from Claude Code 2.1.302, in order with the project root `/work/project` and one state
- **THEN** it gives these events in this order, and `error()` is none:

| Event | Fields |
|---|---|
| `Tool` | `Read`, summary `a.txt` |
| `Tool` | `Write`, summary `b.txt` |
| `FileChanged` | `b.txt` |
| `Tool` | `Edit`, summary `b.txt` |
| `FileChanged` | `b.txt` |
| `Tool` | `Bash`, summary `ls` |
| `Tool` | `Bash`, summary `git status`, which Claude Code refused |
| `Text` | the closing text |
| `Tokens` | model `claude-haiku-5-5`, prompt 33657, candidate 636, total 34293, cached 28851, reasoning 57, cost 0.00144511 |

#### Scenario: Claude Code lines at the edges
- **WHEN** `claude_line_events` reads each row's line with the project root `/work/project` and a fresh state
- **THEN** it gives the row's events, and `error()` is the row's:

| Line | Events | `error()` |
|---|---|---|
| blank, no JSON, a list, or an `assistant` line with no message | none | none |
| `assistant` with an empty text, a `thinking` block or a `tool_use` without a name | none | none |
| `assistant` with a number and then the texts `a` and `b` | `Text` `a`, `Text` `b` | none |
| `assistant` with `Grep` for `fn main` | `Tool` with that summary | none |
| `assistant` with `Glob` for `/work/project/src/*` | `Tool` with the summary `src/*` | none |
| `assistant` with `Read` and an empty input | `Tool` with an empty summary | none |
| `assistant` with `Todo` and the input `{"n":1}`, or without an input | `Tool` with the summary `{"n":1}`, or `{}` | none |
| `user` that answers a tool nobody called | none | none |
| `rate_limit_event` that is `allowed` | none | none |
| `rate_limit_event` that is `rejected` with `resetsAt` 1798916400, or without one | `UsageLimit` with `2027-01-02T19:00:00.000Z`, or with no time | none |
| `result` with `is_error` and the result `Not logged in` | none | `Not logged in` |
| `result` with `is_error`, the subtype `error_max_turns` and no result | none | `Claude Code result: error_max_turns` |
| `result` without `is_error` and the result `ok` | none | none |
| `result` whose `m` used 3 input, 5 cache read, 7 cache creation and 11 output tokens | `Tokens` of `m` with prompt 15, candidate 11, cached 5, and no reasoning or cost | none |

#### Scenario: Files Claude Code changed
- **WHEN** a tool call of `src/a.rs` is followed twice by the same answer
- **THEN** a good answer to `Edit` or `Write` gives one `FileChanged` `src/a.rs`, and an answer to `Read`, a failed one and one to another call give none

#### Scenario: Long Claude Code summaries
- **WHEN** the summary of `Read`, `Bash` and `Grep` has 70 characters
- **THEN** it is kept whole for `Read` and cut to 60 for the other two

### Requirement: Claude harness
`ClaudeHarness` in `osq-kernel-harnesses` SHALL implement the runners kernel's
`Harness` port for Claude Code. `ClaudeHarness::new(bin: String, sandbox: bool,
kill_grace: Duration)` builds one with `Timeouts::default().output_poll`, and
`ClaudeHarness::from_config(config: &Config)` one from `resolve_claude_binary`
of `claude.bin`, `claude.sandbox` and the timeouts' `harness_kill_grace` and
`output_poll`. It SHALL derive `Debug`, `Clone`, `PartialEq` and `Eq`.

- `agent_env()` SHALL return `ANTHROPIC_API_KEY`, `ANTHROPIC_AUTH_TOKEN`,
  `ANTHROPIC_BASE_URL`, `CLAUDE_CODE_OAUTH_TOKEN` and `CLAUDE_CONFIG_DIR`, in
  this order, and `harness_version()` `None`, since no preflight runs.
- `start(request, on_event)` SHALL run the program with `claude_args` of the
  sandbox setting and the request's `model` and `prompt`, in the request's
  `cwd`, with exactly the request's `env` (ADR 007). It is `bare` only when that
  `env` holds an `ANTHROPIC_API_KEY` that is not blank, because Claude Code then
  reads no login. It acts on the request's `timeout`, `stall`, `record`,
  `output` and `adopt` as "Opencode harness" says for opencode, and gives each
  line's events to `on_event` as they come.
- The exit's `error` is the stall text, then the timeout text, then the stream
  state's `error()`, then the trimmed stderr when it is not blank. An exit with
  the code 0 that did not stall has none.

#### Scenario: Runs with a fake Claude Code
- **WHEN** a harness whose program is the crate's `fake-claude/run.sh`, with a `kill_grace` of 300 milliseconds, starts a request with the model `m-role`, the row's mode, timeout and stall
- **THEN** each start ends in under 5 seconds with the row's exit and events, and the fake was given `claude_args` for that model and prompt:

| Mode | Timeout | Stall | Exit code | Timed out | Stalled | Events | `error` |
|---|---|---|---|---|---|---|---|
| `work`, which prints the captured run | none | none | 0 | false | false | as many as the captured run | none |
| `limit`, refused with a reset time | none | none | 1 | false | false | `UsageLimit` with that time | `You have hit your limit` |
| `login`, with noise on stderr | none | none | 1 | false | false | none | `Not logged in` |
| `fail`, with `boom` on stderr | none | none | 2 | false | false | none | `boom` |
| `quiet` | none | none | 3 | false | false | none | none |
| `hang` | 300 ms | none | 124 | true | false | none | `Task execution timed out` |
| `hang` | none | 1 second | 1 | true | true | none | `stalled: no output for 1 seconds` |

#### Scenario: An API key needs no login
- **WHEN** a sandboxed harness starts a request whose `env` holds `ANTHROPIC_API_KEY` as `sk-1`, and then as two spaces
- **THEN** both get the settings with the sandbox, and only the first gets `--bare`

#### Scenario: Claude Code writes to files
- **WHEN** the mode `work` runs once without `output` and once with `output` set to `out/1`
- **THEN** both give the same exit and events, and `out/1.jsonl` holds the captured run

#### Scenario: Claude Code that cannot start
- **WHEN** a harness with the program `/nonexistent/claude` starts a request, and the fake's harness starts one with `adopt` and no files or record
- **THEN** the first gives a `StartError` that starts `cannot start /nonexistent/claude: ` and no event, and the second `cannot adopt without output files and a process record`

#### Scenario: Claude Code built from osq.toml
- **WHEN** `from_config` runs with an empty config, and with `claude.bin` `/opt/claude`, `claude.sandbox` on and `harnessKillGracePeriodMs` 300
- **THEN** it equals `new` with `claude`, no sandbox and 5000 milliseconds, and with `/opt/claude`, the sandbox and 300 milliseconds, and both have the five names above and no version

### Requirement: Named harness
`named_harness(name, config: &Config, env: &BTreeMap<String, String>) ->
Option<Box<dyn Harness>>` in `osq-kernel-harnesses` SHALL build the adapter of
the rust-config `Harness` `name` with that adapter's `from_config`, and give
none for one osq cannot start, so every role starts a harness the same way.

#### Scenario: Harness by name
- **WHEN** `named_harness` is asked for every harness
- **THEN** it gives an adapter exactly for those rust-config "Startable harnesses" names, and the first name of `agent_env()` is `ANTHROPIC_API_KEY` for `Claude` and `OPENCODE_CONFIG` for `Opencode`
