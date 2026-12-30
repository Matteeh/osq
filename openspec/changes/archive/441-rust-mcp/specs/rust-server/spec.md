## ADDED Requirements

### Requirement: Tools
`Dispatch::tools(&self) -> Vec<Tool>` SHALL give the tools an AI client may
call, built from the features' marks alone (ADR 034 section 6): for each
feature in registry order its marked commands, then its marked operations.
Only an item with the access `Read` or `Plan` SHALL be a tool, whatever its
mark. A `Tool` holds `name`, the item's name; `description`, the
`CommandTool`'s or the operation's summary; `inputs`, core's `ToolInput`s,
each a text; and `read_only`, true for `Read`. No tool is named in the
server's code.

#### Scenario: Marked items are tools
- **WHEN** a feature lists one marked command and one marked operation for each of the four accesses, and an unmarked one of each with `Read`
- **THEN** the tools are the marked commands with `Read` and `Plan`, then such operations, with their descriptions and inputs, and `read_only` for those with `Read`

### Requirement: Tool calls
`Dispatch::call_tool(&self, request: &Request) -> Result<ToolAnswer,
DispatchError>` SHALL call the tool `request.operation` names on the
request's project, a command through rust-loop `run_command` and an
operation through `run_operation`. It SHALL refuse, before any feature runs,
a project not served with `UnknownProject`, a name "Tools" does not give
with `UnknownOperation`, whoever calls, and a caller who may not use the
item's access with `NotAllowed`.

`ToolAnswer` holds `text` and `failed`:

- For a command, `text` SHALL be what `osq` prints for it, stdout first and
  then stderr, and `failed` whether its exit code is not 0. The arguments
  are the inputs given, in order.
- For an operation, `text` SHALL be its document, as it is when it is a
  text and as JSON on one line otherwise. An error gives its display, a
  usage error only its message, and a newline.

These inputs SHALL give a failed answer with the row's text and a newline,
without running anything:

| Input | Text |
|---|---|
| a required one is missing, or one is not a text | `<name> must be a string` |
| one the tool does not have | `unknown input: <name>` |
| a command's value that starts with `-`, so no tool reaches an option | `<name> must not start with -` |
| a command's optional one without the one before it | `<name> needs <earlier name>` |

A missing optional input and `null` are the same.

#### Scenario: What a tool gives
- **WHEN** a planner calls a tool that ends in the row's way
- **THEN** the answer is the row's:

| The tool | Text | Failed |
|---|---|---|
| prints `say hi` | `say hi\n` | no |
| gets the arguments `a` and `b c`, and `null` for the third | `make a\|b c\n` | no |
| prints `say red`, has the stderr line `a warning` and the code 1 | `say red\na warning\n` | yes |
| fails with `it broke` after the stderr line `a line before` | `a line before\nsay failed: it broke\n` | yes |
| is an operation that answers with the text `as it is` | `as it is` | no |
| is an operation that answers with `{"a":[1]}` | `{"a":[1]}` | no |
| is an operation that finds nothing | `no such word\n` | yes |
| is an operation that gives a usage error | `a better word\n` | yes |

#### Scenario: Refused tool inputs
- **WHEN** a planner calls a tool with inputs of each row of the requirement's table
- **THEN** the answer is failed with the row's text, and no command or operation ran

#### Scenario: Refused tool calls
- **WHEN** a planner and a person call marked items with `Human` and `Local`, unmarked ones, and a name no item has, a visitor calls a tool with `Plan`, and a planner names another project
- **THEN** they get `UnknownOperation`, `NotAllowed` and `UnknownProject`, and no command or operation ran

### Requirement: MCP server
`McpServer::new(dispatch: Dispatch, project)` with `serve_stdio(self) ->
std::io::Result<()>`, in the server crate's `mcp` module and with `rmcp`,
SHALL answer one AI client over stdin and stdout, one JSON message per line,
and write nothing else to stdout. It SHALL speak MCP `2026-07-28`, which has
no handshake, and the handshake versions `2024-11-05`, `2025-03-26`,
`2025-06-18` and `2025-11-25`, the last one for a version it does not know.

- It SHALL name itself `osq` with the package's version, offer only tools,
  and tell the client to run `plan`, read `plan-prompt.md` and follow it,
  write only inside the change folder, run `lint` until it passes, and leave
  approval to a human.
- It SHALL list the tools of "Tools", each with a JSON Schema object of its
  inputs as strings with their descriptions, the required ones named and no
  other allowed, and `readOnlyHint` from `read_only`.
- A call SHALL go through `call_tool` as `Caller::Planner`, on a thread that
  may block, one at a time in the order the calls arrived. Its result is one
  text with `isError` from `failed`. A name that is no tool gives the error
  -32602 with `Unknown tool: <name>`, and a panic the failed text `the call
  stopped` and a newline.
- When stdin ends, it SHALL let the running call end, write the answers that
  are ready within `rmcp`'s limit of five seconds, and return. A client that
  leaves before its first message is no error.

A line that is not JSON is skipped, as `rmcp` does.

#### Scenario: A session with a handshake
- **WHEN** a client sends, all at once, `initialize` with `2025-11-25`, `notifications/initialized`, `tools/list`, calls of `say` that take 200 milliseconds, panic and end with the code 1, a call of `approve`, the line `not json`, `ping` and a call of `say` without arguments, and closes stdin
- **THEN** every request gets one answer, the calls that run in the order sent, with the server's name, version, tools, texts and errors above, and the command ends with code 0

#### Scenario: Protocol versions
- **WHEN** a client starts with the row's version
- **THEN** the server answers with the row's:

| Client | Server |
|---|---|
| `initialize` with `2024-11-05`, `2025-03-26` or `2025-06-18` | the same version |
| `initialize` with `1999-01-01` | `2025-11-25` |
| `server/discover` with `2026-07-28` in `_meta` | versions that hold `2026-07-28` |
| `tools/call` with `2026-07-28` in `_meta` | the result, with the `resultType` `complete` |
| `tools/list` with `2030-01-01` in `_meta` | the error -32022 |

#### Scenario: A client that says nothing
- **WHEN** a client closes stdin without a message
- **THEN** the command prints nothing and ends with code 0

### Requirement: MCP command
`McpFeature::new(registry: Registry)` in `osq-server` SHALL implement core's
`Feature` with the name `mcp` and one command, `mcp`, in the group
`CommandGroup::SetupAndRunning`, with the summary `serve the planning tools
to an MCP client over stdio`, the usage `[--cwd <dir>]`, the option `--cwd
<dir>` described `the project folder; defaults to the process folder`, and
the access `Local`. It SHALL, in this order:

1. read the arguments, none or `--cwd` and a folder, relative to the root,
   and fail with `FeatureError::usage` `expected [--cwd <dir>]` for anything
   else and with `cannot open <folder>: <error>` for a folder that is not
   there;
2. fail when the environment has an `OSQ_SERVER` that is not empty, with
   `OSQ_SERVER is set, and osq mcp cannot reach a server yet; unset it, or
   run osq-ts mcp` on one line, so a plan is never written to the wrong
   project;
3. fail with `no openspec folder in <folder>; run osq init first`;
4. run "MCP server" for the folder's `Project`, and end with no output and
   the code 0.

Every failure but usage is `FeatureError::failed("mcp", <text>)`.

#### Scenario: MCP command data
- **WHEN** a test reads the name and commands of `McpFeature::new` with a registry
- **THEN** they are the name, the one command, its group, summary, usage, option and access above, with no arguments

#### Scenario: MCP refusals
- **WHEN** the feature runs with `--cwd` alone, `x`, `--cwd a b`, `--root a`, `--cwd` and a missing folder, no arguments in a folder without `openspec`, and the command `serve`
- **THEN** the first four give the usage error, the next two their failure, and the last one `unknown command: serve`

#### Scenario: A configured server
- **WHEN** `mcp` runs in a project with `OSQ_SERVER` set to `http://box/p/a`
- **THEN** it fails with the text of step 2 and answers no message

## MODIFIED Requirements

### Requirement: HTTP server
`HttpServer::start(listener: TcpListener, dispatch: Dispatch, settings:
HttpSettings) -> io::Result<HttpServer>` SHALL answer on the listener it is
given, on threads of its own, until the server is dropped. `HttpSettings`
holds `allowed_hosts` and `max_calls`. `start` and "MCP server" SHALL be the
only places in osq that build an async runtime, so a command that does not
serve starts none. Each call into `Dispatch` SHALL run on a thread that may block, at
most `max_calls` at once, and the rest SHALL wait. `address()` gives the
bound address, `announcer()` the `Announcer` of "Change events", and
`run_until_signal(self, ready)` listens for SIGINT and
SIGTERM, then calls `ready`, and returns after the first signal, without
waiting for calls that still run.

#### Scenario: Calls at once
- **WHEN** a server with `max_calls` 2 gets six requests at the same time for an operation that takes 150 milliseconds and counts how many of it run
- **THEN** every request is answered with 200, and exactly 2 ran at once at most
