## ADDED Requirements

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
