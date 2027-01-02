# rust-harnesses

## MODIFIED Requirements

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

## ADDED Requirements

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
