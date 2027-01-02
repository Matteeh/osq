# rust-server Specification

## Purpose

The server answers requests about one project over HTTP on this machine: `http` translates, `dispatch` is the one door to the features, and the features come from the registry the CLI passes in (ADR 034). It holds no logic about changes, tasks or gates.

## Requirements

### Requirement: Code ownership
<!-- source: crates/apps/server/** -->
The rust-server capability SHALL own the `osq-server` crate: its manifest,
its source and its tests.

#### Scenario: Server crate ownership
- **WHEN** file ownership is resolved for the server app
- **THEN** system maps `crates/apps/server/**` to rust-server

### Requirement: Access check
`Caller` in `osq-server` SHALL say who asks, as a transport proved it:
`Visitor`, someone who only reached the server; `Planner`, a program that
plans; or `Person`, a person who acted. `may_use(self, access: Access) ->
bool` SHALL be the one place that compares a caller with rust-core
"Access".

#### Scenario: Access by caller
- **WHEN** `may_use` is asked for each caller and access
- **THEN** it gives the row's answers:

| Access | `Visitor` | `Planner` | `Person` |
|---|---|---|---|
| `Read` | yes | yes | yes |
| `Plan` | no | yes | yes |
| `Human` | no | no | yes |
| `Local` | no | no | no |

### Requirement: Dispatch
`Dispatch` SHALL be the one way a transport reaches a feature.
`Dispatch::new(registry: Registry, project: Project)` takes the loop
kernel's registry and the one project served. `run(&self, request:
&Request) -> Result<OperationRun, DispatchError>` SHALL, for a `Request` of
the `caller`, the `project`'s name, the `operation`'s name and its `input`:

1. find the project by its name, or give `UnknownProject`;
2. build a fresh set of features and find the operation, or give
   `UnknownOperation`;
3. check the caller, or give `NotAllowed` with the operation's name;
4. run rust-loop `run_operation` with the project's root and the input.

A refused request SHALL call no feature's `call`. `projects()` and
`operations()` list what the server serves. `Request` and `DispatchError`
are owned data and derive `Clone`, `Debug`, `PartialEq` and `Eq`, and
nothing in `dispatch` names a transport, so tests use it without a socket.
A `DispatchError` displays as `unknown project: <name>`, `unknown operation:
<name>` or `not allowed: <name>`.

#### Scenario: Requests through the door
- **WHEN** a `Dispatch` for the project `box` at `/work/box` runs the row's request with an empty object as input, over a feature that lists `hidden` with `Read`, `plan`, `human` and `local` with the access of their names, and answers with its call's root, operation and input
- **THEN** it gives the row's result:

| Caller | Project | Operation | Result |
|---|---|---|---|
| `Visitor` | `box` | `hidden` | the answer, with the root `/work/box` |
| `Visitor` | `box` | `plan` | `NotAllowed("plan")` |
| `Planner` | `box` | `plan` | the answer |
| `Planner` | `box` | `human` | `NotAllowed("human")` |
| `Person` | `box` | `human` | the answer |
| `Person` | `box` | `local` | `NotAllowed("local")` |
| `Person` | `box` | `nope` | `UnknownOperation("nope")` |
| `Person` | `other` | `hidden` | `UnknownProject("other")` |

#### Scenario: The door lists projects and operations
- **WHEN** the same `Dispatch` is asked for its projects and operations, and runs the operation `echo` with the input `{"word":"hi"}`
- **THEN** it lists the one project and the feature's operations in order, and the answer holds that input

#### Scenario: Refusal text
- **WHEN** `UnknownProject("a")`, `UnknownOperation("b")` and `NotAllowed("c")` are displayed
- **THEN** they read `unknown project: a`, `unknown operation: b` and `not allowed: c`

### Requirement: Projects
A `Project` SHALL hold the `name` it has after `/p/` in the server's paths
and its `root`. `Project::at(root)` SHALL name it after the root's last path
part, with every character other than an ASCII letter, a digit, `.`, `_` and
`-` written as `-`, as TypeScript's server does, and a root with no last
part `project`.

#### Scenario: Project names
- **WHEN** `Project::at` is given the row's root
- **THEN** it keeps the root and has the row's name:

| Root | Name |
|---|---|
| `/work/osq` | `osq` |
| `/work/My_app-2.0` | `My_app-2.0` |
| `/work/a b/{c}` | `-c-` |
| `/work/näma` | `n-ma` |
| `/` | `project` |

### Requirement: HTTP server
`HttpServer::start(listener: TcpListener, dispatch: Dispatch, settings:
HttpSettings) -> io::Result<HttpServer>` SHALL answer on the listener it is
given, on threads of its own, until the server is dropped. `HttpSettings`
holds `allowed_hosts`, `max_calls` and `dashboard`, the "Dashboard files" it
shows. `start` and "MCP server" SHALL be the
only places in osq that build an async runtime, so a command that does not
serve starts none. Each call into `Dispatch` SHALL run on a thread that may block, at
most `max_calls` at once, and the rest SHALL wait. `address()` gives the
bound address, `announcer()` the `Announcer` of "Change events", and
`run_until_signal(self, ready)` listens for SIGINT and
SIGTERM, then calls `ready`, and returns after the first signal, without
waiting for calls that still run. `start` also fails when the system gives no
random bytes for the "Write token".

#### Scenario: Calls at once
- **WHEN** a server with `max_calls` 2 gets six requests at the same time for an operation that takes 150 milliseconds and counts how many of it run
- **THEN** every request is answered with 200, and exactly 2 ran at once at most

### Requirement: Request guard
Before a path is looked at, the server SHALL check two things, in this
order:

1. The request has exactly one `Host` header, and its value is
   `127.0.0.1:<port>`, `localhost:<port>` with the server's own port, or
   equal to an entry of `allowed_hosts`. Otherwise the answer is 403 with
   `{"error":"request refused"}`, for a read too, so a page of another site
   cannot read a project through a name it controls.
2. The method is GET or HEAD, or the one that the path below `/api/` or
   `/p/<project>/api/` takes for a write: POST for `actions/<change>` and for the path of an operation that writes, as "Writing operations" says, and on a
   server that runs commands for other machines also POST for `commands` and PUT
   for `files/<change>`. Otherwise the answer is 405 with `{"error":"method not
   allowed"}` and an `Allow` that names GET, HEAD and that method.

#### Scenario: Hosts a request may name
- **WHEN** a server on port `<port>` with the allowed hosts `box.example.ts.net` and `box.lan:8443` gets a GET of a path it answers, with the row's `Host` headers, and then a POST with the host `evil.example`
- **THEN** each GET has the row's status, a 403 with the body above, and the POST is refused with 403 and not 405:

| Host | Status |
|---|---|
| `127.0.0.1:<port>` | 200 |
| `localhost:<port>` | 200 |
| `box.example.ts.net` | 200 |
| `box.lan:8443` | 200 |
| `box.lan` | 403 |
| `127.0.0.1` | 403 |
| `127.0.0.1` with another port | 403 |
| `evil.example` | 403 |
| `127.0.0.1:<port>.evil.example` | 403 |
| none | 403 |
| `127.0.0.1:<port>` and `evil.example` | 403 |

#### Scenario: Other methods
- **WHEN** a client with an allowed host sends POST, PUT, PATCH, DELETE and OPTIONS to a path the server answers and to one it does not
- **THEN** each answer is 405 with the header and the body above

### Requirement: Operation routes
The server SHALL answer the path of every operation with `Read` that has one, under
`/p/<project>/api/` for its project and, for the first project, also under
`/api/`, as TypeScript's local server does. It SHALL run the operation as
`Caller::Visitor`, with the path's parameters, percent-decoded, as the
members of the input. A query string is ignored. Besides `events` and
`actions/{change}`, which "Change events" and "Taps over HTTP" answer in the
same two places, "Dashboard pages"
SHALL answer every other path. No route names an operation or a feature
in the server's code.

#### Scenario: Paths of an operation
- **WHEN** a server for the project `box` gets a GET of the row's path, over a feature that offers `echo` at `echo/{word}` and `hidden` with no path, both with `Read`, and answers with its call
- **THEN** the answer has the row's status and body, and the headers of "JSON answers":

| Path | Status | Body |
|---|---|---|
| `/api/echo/hi` | 200 | the call of `echo` with the input `{"word":"hi"}` |
| `/api/echo/hi?word=no` | 200 | the same |
| `/api/echo/a%20b` | 200 | the call of `echo` with the input `{"word":"a b"}` |
| `/p/box/api/echo/hi` | 200 | the call of `echo` with the input `{"word":"hi"}` |
| `/p/other/api/echo/hi` | 404 | `{"error":"not found"}` |
| `/api/hidden` | 404 | `{"error":"not found"}` |
| `/api/echo` | 404 | `{"error":"not found"}` |
| `/echo/hi` | 404 | `{"error":"not found"}` |
| `/other.js` | 404 | `{"error":"not found"}` |

#### Scenario: HEAD request
- **WHEN** a client sends HEAD to a path the server answers and to one it does not
- **THEN** each answer has the status and headers of GET and no body

### Requirement: JSON answers
Every answer but the stream of "Change events" and the files of "Dashboard
pages" SHALL be JSON on one line with `Content-Type: application/json;
charset=utf-8` and `Cache-Control: no-store`, keys in byte order as
TypeScript's server writes them, and no header that allows another origin. A
reply gives 200 with its document. Anything else gives `{"error": <text>}`
with the error's display and the status of its row, and never ends the
server:

| What the call gives | Status |
|---|---|
| `FeatureError::Usage` | 400 |
| `DispatchError::NotAllowed` | 403 |
| `FeatureError::NotFound`, an unknown operation or an unknown project | 404 |
| `FeatureError::Conflict` | 409 |
| any other `FeatureError` | 500 |
| a panic, with the text `the call stopped` | 500 |

#### Scenario: Failed operations
- **WHEN** a client gets an operation that fails in the row's way, and then one that answers
- **THEN** the answers have the row's status and error, and the last one is 200:

| The operation gives | Status | Error |
|---|---|---|
| `usage("usage", "needs a word")` | 400 | `usage of usage: needs a word` |
| `not_found("no change matches 7")` | 404 | `no change matches 7` |
| `conflict("two changes match 7")` | 409 | `two changes match 7` |
| `failed("failed", "the disk is full")` | 500 | `failed failed: the disk is full` |
| a panic | 500 | `the call stopped` |

### Requirement: Serve command
`ServeFeature::new(registry: Registry)` in `osq-server` SHALL implement
core's `Feature` with the name `serve` and one command, `serve`, in the group
`CommandGroup::SetupAndRunning`, with the summary `answer the project's
documents over HTTP on this machine`, the usage `[--port <port>]`, the option
`--port <port>` described `listen on this port instead of serve.port`, and
the access `Local`. It SHALL, in this order:

1. read the arguments, none, `--port` and a port, or `--server` alone, which is
   "Server mode" and in neither the usage nor the options, and fail with
   `FeatureError::usage` before anything is read: `the port must be an
   integer from 0 through 65535` for another port, `expected [--port
   <port>]` for anything else;
2. read the config with rust-config `load_config`;
3. refuse a root with no `openspec` folder with `no openspec folder in
   <root>; run osq init first`;
4. bind `127.0.0.1` on the port, or fail with `cannot listen on
   127.0.0.1:<port>: <error>`;
5. start the server for `Project::at(<root>)` with `serve.allowedHosts` and
   `serve.maxCalls` and `Dashboard::built()`, then "Project watch", or fail with `cannot watch
   <path>: <error>`, print `http://127.0.0.1:<bound port>/` and a newline on
   stdout, and answer until SIGINT or SIGTERM. The command then ends with
   no output and the code 0.

Steps 2 to 5 fail with `FeatureError::failed("serve", <text>)`. Another
command gives `FeatureError::unknown_command`.

#### Scenario: Serve command data
- **WHEN** a test reads the name and commands of `ServeFeature::new` with a registry
- **THEN** they are the name, the one command, its group, summary, usage, option and access above, with no arguments

#### Scenario: Serve refusals
- **WHEN** the feature runs the row's arguments on the row's root
- **THEN** it gives the row's error:

| Root | Arguments | Error |
|---|---|---|
| an empty folder | `--open` | usage `expected [--port <port>]` |
| an empty folder | `--port` | usage `expected [--port <port>]` |
| an empty folder | `--open`, `1` | usage `expected [--port <port>]` |
| an empty folder | `--port`, `65536` | usage `the port must be an integer from 0 through 65535` |
| an empty folder | `--port`, `x` | usage `the port must be an integer from 0 through 65535` |
| an empty folder | none | failed `no openspec folder in <root>; run osq init first` |
| a project whose `osq.toml` holds `[serve]` and `port = -1` | none | failed `serve.port must be an integer from 0 through 65535` |
| a project | `--port` and a port another listener holds | failed, starting with `cannot listen on 127.0.0.1:<port>: ` |
| a project | the command `watch` | `unknown command: watch` |

#### Scenario: Serving until a signal
- **WHEN** `serve` runs with no arguments in a process of its own, in a project whose `osq.toml` holds `[serve]`, `port = 0` and `allowedHosts = ["box.lan"]`, and a client reads the printed address, asks it once with its own host and once with the host `box.lan` under `/p/<project>/`, and then sends SIGINT, and in a second run SIGTERM
- **THEN** the address is loopback with a port other than 4173, both answers are 200, and the process ends with code 0

### Requirement: Change events
The server SHALL answer GET of `/p/<project>/api/events` for its project,
and of `/api/events` for the first one, with 200, `Content-Type:
text/event-stream; charset=utf-8`, `Cache-Control: no-store` and a body that
stays open: server-sent events that say something changed, and never what
(ADR 034 section 8). HEAD SHALL have the same status and headers and no body.
The "Request guard" comes first, as for every path.

`Announcer`, a cloneable handle in `osq-server`, SHALL send one event to every
connected client with `changed(&self, ids: Vec<u64>)`: `event: changed` and
`data: {"ids":[<ids>]}`, the ids as given. No ids means that anything may have
changed. With no client it does nothing. The event holds no other state.

- The first thing in a stream SHALL be `id: osq`, on its own, which a browser
  keeps and shows to nobody. A browser that connects again sends it back as
  `Last-Event-ID`, and a request with that header SHALL get a `changed` event
  without ids at once, with that id, because it may have missed events.
- A client that reads too slowly SHALL get one event without ids in place of
  the events it missed. It never holds up another client or the announcer.
- An open stream SHALL take none of the `max_calls` calls.
- Every stream SHALL end when the server is dropped or stopped by a signal.

#### Scenario: Events reach every client
- **WHEN** one client opens `/api/events` and another `/p/box/api/events` of a server for the project `box`, and the announcer is given the ids 1 and 10, and then none
- **THEN** both answers have the status and headers above, and both clients read `id: osq`, then `event: changed` with `data: {"ids":[1,10]}`, then `event: changed` with `data: {"ids":[]}`, and nothing more

#### Scenario: A client connects again
- **WHEN** a client opens `/api/events` with the header `Last-Event-ID: osq`, and the announcer is then given the id 3
- **THEN** its first event is `id: osq`, `event: changed` and `data: {"ids":[]}`, and the next one has the id 3

#### Scenario: A client that falls behind
- **WHEN** a client reads its first event and then nothing, while the announcer is given the ids 1 to 20000 400 times, and then reads on
- **THEN** it reads an event without ids before it has read 400 events

#### Scenario: Streams take no call
- **WHEN** three clients hold a stream open on a server with `max_calls` 1, and another client sends the row's request
- **THEN** it gets the row's status, and the HEAD answer has the stream's headers and no body:

| Request | Host | Status |
|---|---|---|
| GET of an operation's path | the server's own | 200 |
| HEAD of `/api/events` | the server's own | 200 |
| POST of `/api/events` | the server's own | 405 |
| GET of `/api/events` | `evil.example` | 403 |
| GET of `/p/other/api/events` | the server's own | 404 |

#### Scenario: A stopped server ends its streams
- **WHEN** a client holds a stream open and the server is dropped
- **THEN** the client reads the end of the stream

### Requirement: Project watch
While `osq serve` runs, one rust-loop "Change news" of the project SHALL give
the server's announcer each item it reads, on a thread of its own, with
`serve.eventDebounceMs` as `gather`, `watch.pollSeconds` as `poll` and `HOME`
as the home folder. It SHALL start before the address is printed, so no change
after that is lost, and SHALL be stopped after the signal. The server watches
no file itself.

#### Scenario: File changes reach a client
- **WHEN** `serve` runs in a process of its own with `eventDebounceMs = 300`, a client holds `/api/events` open, a test writes the row's files below `openspec/`, one row after the other, and then sends SIGTERM
- **THEN** the client reads one `changed` event with the row's ids for each row and no second one within half a second, then the end of the stream, and the process ends with code 0:

| Files | Ids |
|---|---|
| `changes/001-a/tasks/1.md`, `changes/001-a/tasks/2.md` | 1 |
| `changes/002-b/proposal.md`, `changes/001-a/tasks/1.md` | 1, 2 |
| `specs/x/spec.md` | none |

#### Scenario: A project that cannot be watched
- **WHEN** `serve` runs in a project whose `openspec` folder may not be read
- **THEN** it fails with a text that starts with `cannot watch <root>/openspec: `

#### Scenario: An approval while serving
- **WHEN** the built `osq serve` runs in a project with git on and a change `001-alpha-twice` that waits for its approval, a client holds `/api/events` open, another reads `/api/inbox`, then `osq approve 1` runs, and once the stream is quiet a file of the change is written in its new worktree
- **THEN** the read gives no event within 1.5 seconds, the approval gives at least one, and the last write gives one with the id 1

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

### Requirement: Taps
`Action` in `osq-server` SHALL be what a person can do with a change:
`Approve`, `Land`, `Reject` with a `reason`, `Retry` with a `target`, and
`Plan` with optional `notes`. `Dispatch::act(&self, caller: Caller, project:
&str, change: &str, action: &Action) -> Result<ActionResult, DispatchError>`
SHALL run the action's command on the project through rust-loop `run_command`,
with the arguments of its row and no others:

| Action | Command and arguments |
|---|---|
| `Approve` | `approve <change>` |
| `Land` | `land <change>` |
| `Reject` | `reject <change> --reason <reason>` |
| `Retry` | `retry <change> <target>` |
| `Plan` | `plan <change> --run`, and `--notes <notes>` when it has them |

It SHALL refuse, before any feature runs, a project not served with
`UnknownProject`, a command no feature lists with `UnknownOperation`, and a
caller who may not use the command's access with `NotAllowed`. The command's
own checks decide whether the change allows it now.

`ActionResult` holds `exit_code`, `stdout`, `stderr` and `error`. A command
that ends gives its code, its text and its stderr lines. One that fails gives
the code 1, no stdout, its stderr lines and the error's display as `error`.
Warnings, and then the failures of the features that react, SHALL follow in
`stderr`, and a failure makes the code 1, as on the command line. Every line of
`stderr` ends with a newline.

#### Scenario: Commands of a tap
- **WHEN** a person runs each action of the table on the change `7`, and `Plan` both without notes and with `use it`, over a feature that prints its command and arguments
- **THEN** each gives the code 0 and prints the row's command and arguments

#### Scenario: What a tap gives
- **WHEN** a person runs `Land` on a change whose command fails with `not archived` after the stderr lines `one` and `two`, a visitor and a planner run `Land`, a planner runs `Plan`, a person names the project `other`, and a person runs `Land` over no feature
- **THEN** the first gives the code 1, no stdout, `one\ntwo\n` as stderr and the error `land failed: not archived`, and the others `NotAllowed("land")` twice, the command's result, `UnknownProject("other")` and `UnknownOperation("land")`

### Requirement: Write token
Each `HttpServer` SHALL make one token for taps when it starts, and another for
"Commands from another machine" when it runs them: 32 bytes from the
operating system's random source, as 64 hex digits. Each SHALL be kept in memory
only, and SHALL never be logged or written to a file.

#### Scenario: A token for each start
- **WHEN** two servers start and a client reads a change's actions on each
- **THEN** both tokens are 64 hex digits, they differ, and the two halves of one differ too

### Requirement: Taps over HTTP
The server SHALL answer `/p/<project>/api/actions/{change}` for its project,
and `/api/actions/{change}` for the first one, after the "Request guard".

GET gives the document of the operation `actions` for the change with the
member `token`, the "Write token". A request with an `Origin` header that is
not allowed SHALL get 403 with `{"error":"request refused"}`, so only osq's own
page reads the token.

POST runs one tap as `Caller::Person`. The checks come in this order:

1. The "Write proof", else 403 with `{"error":"write request refused"}`.
2. The change, percent-decoded once, is neither `.` nor `..`, holds no `/`,
   `\` or NUL, and does not start with `-`, so no path reaches an option.
   Otherwise the answer is 400 with `{"error":"unsafe change selector"}`, for
   GET too.
3. No other tap runs on the project, and no write of "Commands from another
   machine", else 409 with `{"error":"another action
   is running"}`. The request SHALL not wait.
4. The body reads as "Tap bodies" says.

The answer is then 200 with `exitCode`, `stdout`, `stderr` and `error`, whatever
the exit code; `error` is null, or an object with the error's text as `message`
and `next` null. The connection SHALL stay open until the command ends. When
the client goes away, the command runs on and still counts as running. A
refused body and a panic SHALL free the project for the next tap.

#### Scenario: Actions with the token
- **WHEN** a client reads the row's path on a server for the project `box`, over a feature that answers `actions` with its input
- **THEN** it gets the row's answer, and a PUT gets 405 with `Allow: GET, HEAD, POST`:

| Path | `Origin` | Answer |
|---|---|---|
| `/api/actions/1` | the server's own | 200 with the input and the token |
| `/p/box/api/actions/1` | none | the same |
| `/api/actions/1` | `https://evil.example` | 403 `request refused` |
| `/api/actions/404`, a change that does not exist | the server's own | 404 with the feature's text |
| `/p/other/api/actions/1` | the server's own | 404 `not found` |

#### Scenario: One tap at a time
- **WHEN** a tap runs until the test lets it go on, and a second one comes for the same project on its other path; then a body that is not JSON is sent, then a tap whose command panics, then a valid one
- **THEN** the second gets 409, the first 200, and the last three 400, 500 with `the call stopped`, and 200

### Requirement: Write proof
A write SHALL prove that it comes from osq's own page, or from an osq that read
the token, with all three of these:

- exactly one `Origin` header, which is `http://` or `https://` followed by a
  host that "Request guard" allows;
- a `Content-Type` whose media type is `application/json`, in any case and with
  any parameters;
- an `X-Osq-Token` header equal to the "Write token" of its path, compared in a time that
  says nothing about where the two differ.

It SHALL be checked before the body is read.

#### Scenario: A write without proof
- **WHEN** a valid tap is sent with one thing changed as in the row
- **THEN** it gets 403 with `{"error":"write request refused"}`, and no command runs:

| Header | Value |
|---|---|
| `Origin` | none, `https://evil.example`, `null`, the server's host with another port, `ftp://` and an allowed host, or two of them |
| `Content-Type` | none, or `text/plain` |
| `X-Osq-Token` | none, empty, one digit short, one digit long, the last digit changed, or the first two changed by the same bit |

#### Scenario: A write through a proxy
- **WHEN** a tap comes with an allowed host of the settings as `Host`, `https://` and that host as `Origin`, the token and `Application/JSON ; charset=utf-8`, and another is sent to `/api/changes/1`
- **THEN** the first gets 200 and the second 405

### Requirement: Tap bodies
A tap's body SHALL be a JSON object of at most 1 MiB whose `verb` is one of
`approve`, `land`, `reject`, `retry` and `plan`. `reject` needs a `reason` and
`retry` a `target`, each a text that is not empty; `plan` may have `notes`,
such a text; and `approve` may have `opened`, a list of texts, which is checked
and not used. Another member SHALL be ignored. Any other body SHALL give 400
with a text of the scenario below, and no command runs.

#### Scenario: Bodies of a tap
- **WHEN** a tap for the change `7` has the row's body, over a feature that prints its command and arguments
- **THEN** it gets 200 with the row's command, or 400 with the row's text:

| Body | Answer |
|---|---|
| `{"verb":"approve"}`, or with `"opened":["rules_path"]` | `approve 7` |
| `opened` is `"rules_path"` or `[7]` | `approve opened must be a list of strings` |
| `{"verb":"land"}` | `land 7` |
| `{"verb":"reject","reason":"--no"}` | `reject 7 --reason --no` |
| `reject` with a reason of 500,000 characters | the command with that reason |
| `reject` with no reason, or an empty one | `reject requires a non-empty string reason` |
| `{"verb":"retry","target":"2"}` | `retry 7 2` |
| `retry` with the target `2` as a number | `retry requires a non-empty string target` |
| `{"verb":"plan"}` | `plan 7 --run` |
| `{"verb":"plan","notes":"use it"}` | `plan 7 --run --notes "use it"` |
| `plan` with empty notes | `plan notes must be a non-empty string` |
| `{"verb":"sync"}` or `{}` | `verb must be approve, land, reject, retry, or plan` |
| `[]` | `body must be a JSON object` |
| `{` | `body is not valid JSON` |
| more than 1 MiB | `body does not read` |

#### Scenario: Unsafe selectors
- **WHEN** GET and a tap name the change `--base-ok`, `a%2Fb`, `a%5Cb`, `%2E%2E`, `%2E`, `a%00` or `%FF`
- **THEN** each gets 400 with `{"error":"unsafe change selector"}`

### Requirement: Dashboard files
`Dashboard` in `osq-server` SHALL hold the files of the built dashboard by
their path below its folder, such as `assets/index.js`, and may be empty.
`Dashboard::of(files)` makes one of the files it is given, and
`Dashboard::default()` an empty one. `Dashboard::built()` SHALL give the files
of `ui/dist` in this repository through the crate `rust-embed`: in a release
build they are inside the program, and the build SHALL fail when the folder is
missing; any other build SHALL compile without the folder and read it from
disk when the server starts.

#### Scenario: A dashboard of given files
- **WHEN** a test compares `Dashboard::of` of no files, of one file and of the same file again with `Dashboard::default()` and with each other
- **THEN** the first equals the default one, the second does not, and the last two are equal

### Requirement: Dashboard pages
The server SHALL answer a GET of every path that no other requirement gives a
route with a file of its `Dashboard`: the path after `/p/<project>/` for its
project, else after `/`, and `index.html` for an empty one. The path SHALL
equal the file's as written, without percent-decoding, so nothing outside the
dashboard can be named.

- `index.html` SHALL have `Content-Type: text/html; charset=utf-8`,
  `Cache-Control: no-cache` and a `Content-Security-Policy` that lets the page
  load only from this server, equal to TypeScript's
  `UI_CONTENT_SECURITY_POLICY`.
- A file below `assets/`, whose name changes with its content, SHALL have
  `Cache-Control: public, max-age=31536000, immutable`, and any other one
  `no-cache`. Its `Content-Type` SHALL be the one of its extension, and
  `application/octet-stream` for an extension that is not in the scenario.
- `/p/<project>` without the last `/` SHALL be 308 to `/p/<project>/`, because
  the page's links are relative.
- With an empty `Dashboard` the page SHALL be an HTML page that says this osq
  was built without its dashboard, and to run `pnpm build`.
- Anything else SHALL be 404 with `{"error":"not found"}`.

#### Scenario: Files of the dashboard
- **WHEN** a server for the project `box` shows a dashboard of the row's files, and a client gets the row's path, and then `assets/plex-CDDApCn2.woff2` with HEAD
- **THEN** each answer is 200 with the file, the row's type and caching, and the policy for the page only, and the last one has `font/woff2`, its length and no body:

| Path | Type | Caching |
|---|---|---|
| `/`, `/index.html`, `/p/box/`, `/?x=1` | `text/html; charset=utf-8` | `no-cache` |
| `/assets/index-JvbK_tRa.js`, and the same below `/p/box/` | `text/javascript; charset=utf-8` | immutable |
| `/assets/index-DOedYDo3.css` | `text/css; charset=utf-8` | immutable |
| `/licenses/plex-OFL.txt` | `text/plain; charset=utf-8` | `no-cache` |
| `/icon.svg` | `image/svg+xml` | `no-cache` |
| `/icon.png` | `image/png` | `no-cache` |
| `/assets/other.bin` | `application/octet-stream` | immutable |
| `/noextension` | `application/octet-stream` | `no-cache` |

#### Scenario: Paths beside the dashboard
- **WHEN** a client asks the same server for the row's path
- **THEN** it gets the row's answer:

| Request | Answer |
|---|---|
| GET `/assets`, `/assets/`, `/api`, `/api/nope`, `/nope.js` | 404 `{"error":"not found"}` |
| GET `/../index.html`, `/%2E%2E/index.html`, `/index%2Ehtml` | the same |
| GET `/p/`, `/p/other/`, `/p/other/index.html` | the same |
| GET `/p/box` | 308 to `/p/box/` |
| POST `/` | 405 |

#### Scenario: A program without its dashboard
- **WHEN** a server with an empty `Dashboard` gets `/`, `/p/box/`, `/assets/index-JvbK_tRa.js` and an operation's path
- **THEN** the first two are 200 with an HTML page that holds `<code>pnpm build</code>`, the third is 404 and the last one 200

### Requirement: Forwarded commands
`CommandLine` in `osq-server` SHALL be a command's name and its arguments as
someone typed them on another machine. `Dispatch::forward(caller, project,
line) -> Result<Printed, DispatchError>` SHALL run it on the project through
rust-loop `run_command` and give the run's `printed()`. It SHALL refuse, before
any feature runs, a project not served, a command no feature lists, and a
caller who may not use rust-core `access_of` for the arguments.
`only_reads(line)` SHALL say whether that access is `Read`.

`Dispatch::as_server()` SHALL give a dispatch that lets other machines run
commands, and `is_server()` say whether it does. `Dispatch::new` does not, and
neither does `osq serve`.

#### Scenario: Forwarding callers
- **WHEN** each caller forwards a command of each access level, without a socket
- **THEN** a visitor runs only `Read`, a planner also `Plan`, a person also `Human`, and nobody `Local`; the rest is `NotAllowed` with the command's name; only the `Read` one only reads; and the project `other` is `UnknownProject`

### Requirement: Commands from another machine
A server over a dispatch that `is_server()` SHALL answer
`/p/<project>/api/commands` for its project and `/api/commands` for the first one. GET SHALL give
`{"token": <token>}`, the second "Write token", and refuse a foreign `Origin` as
"Taps over HTTP" does.

POST SHALL need the "Write proof" and a body of at most 1 MiB,
`{"command": <text>, "args": [<text>]}`. It SHALL run that command line as
`Caller::Person` and answer 200 with `stdout`, `stderr` and `exitCode` when the
command ends, whatever its code. The connection SHALL stay open until then, and
the command SHALL run on when the client goes away.

A command line that only reads SHALL run at once. Every other one SHALL wait
for its turn. A project has one turn to write, which commands, uploaded plan
files and taps share, so two of them never run at the same time.

#### Scenario: A command from another machine
- **WHEN** a client sends the row's command line to both paths, over a feature that prints its command and arguments with the code 3
- **THEN** each gets the row's answer:

| Command line | Answer |
|---|---|
| `status` | 200, `status \n`, code 3 |
| `plan` with `a b` and an empty argument | 200, `plan a b\|\n`, code 3 |
| `land`, which fails after a line on stderr | 200, no stdout, the line and `land failed: not archived\n`, code 1 |
| `watch`, a `Local` command | 403 `not allowed: watch` |
| `status` with a local argument | 403 `not allowed: status` |
| `nope` | 404 `unknown operation: nope` |
| `land`, which panics | 500 `the call stopped` |
| `land` after that | 200 |

#### Scenario: Refused remote writes
- **WHEN** a client sends a body that is not JSON, a list, or an object with no `command`, no `args`, a number as the command, a text as `args` or a number in them; then a command and an upload with a wrong token; then a GET of both endpoints with a foreign `Origin`; then another method
- **THEN** the bodies get 400 with `body is not valid JSON`, `body must be a JSON object` and `body must be {"command": "<name>", "args": ["<text>"]}`; the wrong tokens 403 with `write request refused`; the foreign reads 403 with `request refused`; and the methods 405 with the `Allow` of "Request guard"

#### Scenario: One write at a time
- **WHEN** a forwarded `land` runs until the test lets it go on, and a `status`, a `plan`, an upload of plan files and a tap come
- **THEN** `status` ends at once, the tap gets 409, and the other two end with 200, but only after `land`

#### Scenario: No commands from osq serve
- **WHEN** a server over a dispatch that is no server gets a GET, a POST and a PUT of `/api/commands` and `/p/box/api/files/1`
- **THEN** each GET is 404, and the others are 405 with `Allow: GET, HEAD`

### Requirement: Plan files from another machine
A server over a dispatch that `is_server()` SHALL answer
`/p/<project>/api/files/{change}` for its project and `/api/files/{change}` for
the first one. GET SHALL answer the operation `read_files` for the change as a
visitor, and refuse a foreign `Origin`. PUT SHALL need the "Write proof" and a
JSON object as its body, and answer the operation `replace_files` as a planner,
with the path's change and the body's `files` and nothing else from the body.
It waits for its turn as a command does. An unsafe change is refused as "Taps
over HTTP" says. No other path of the server writes a file.

#### Scenario: Plan files from another machine
- **WHEN** a client reads and replaces the files of the change `1`, with a body that also holds `change` as `2` and another member, then replaces those of `9`, which the feature refuses as approved, then names `..%2Fx` and `-p`
- **THEN** the feature gets `{"change":"1"}` and then `{"change":"1","files":{...}}`, and the answers are 200, 200, 409 with the feature's text, and 400 with `unsafe change selector`

### Requirement: Server document
`Dispatch::named(name, home)` SHALL give a dispatch that says what it is, and
`server_document(project) -> Option<Value>` SHALL give an object with exactly
TypeScript's keys: the server's `name`, the `project`, its `path`
`/p/<project>/`, `service` and `watcher`, each the record of rust-storage
"Watch state records" with TypeScript's keys or `null`, and `log`, the path of
`watch.log`. It reads the records on every call. It gives none for a dispatch
with no name and for a project not served.

`HttpServer` SHALL answer it on `/api/server` and `/p/<project>/api/server` for
a dispatch with a name, and 404 there for any other, as for `osq serve`.

#### Scenario: What a server says about itself
- **WHEN** a client reads both paths of a server with no name, and of one named `Box one` with no records, then with a live service record and a watcher record in the background, then in a terminal with a reason to wait
- **THEN** the first answers 404, and the others the records as they are at that moment

### Requirement: Server lands publish
On a dispatch that `is_server()`, a tap's and a forwarded `land` SHALL run with
`--publish` added after its arguments. No other command gets it, and a `land`
through any other dispatch does not.

#### Scenario: A server's land publishes
- **WHEN** a test taps `land` and `retry` and forwards `land 1`, on a dispatch and on the same one `as_server()`
- **THEN** only the server's two lands run with `1 --publish`

### Requirement: Server ends between commands
`HttpServer::run_until(ready, ended)` SHALL do what `run_until_signal` does, and
also end when `ended` says so, which it asks every 500 milliseconds. It SHALL
never end while a command runs that holds the project's turn: it waits for the
turn, keeps it, so that no waiting command starts, gives the last answer 500
milliseconds to reach its client, and then ends without waiting for reads or
open event streams.

#### Scenario: A server ends between commands
- **WHEN** a command runs on a server, `ended` starts to say so, and the command ends more than a second later
- **THEN** the server runs until the command has ended, its client gets the answer, and then nothing answers

### Requirement: Server mode
`serve --server` SHALL run an osq server, which only the supervisor of rust-watch
"Server supervisor" starts. It does what `serve` does, except that:

- the port is `serve.server.port`, the project is named with `project_name`, and
  the dispatch is `as_server()` and named `serve.server.name`, or this machine's
  name as `/proc/sys/kernel/hostname` has it;
- it fails with `HOME is not set` without that variable;
- it runs through `run_until`, and ends once `read_server_record` gives none,
  with the code 0, or once its program's file has another size or modified time
  than at its start, with the code 75. A program that is missing for a moment is
  no new build.

#### Scenario: Server mode ends
- **WHEN** `serve --server` runs from a copy of the program with a live `server.json`; in one run the test removes the record, and in another, which has a `name` and a `project`, it replaces the copy
- **THEN** both answer `/p/<project>/api/server` with their name, the first with the machine's, and `/api/commands` with a token; the first runs on while the record is there and ends with 0, and the second ends with 75

### Requirement: Writing operations
The server SHALL answer the path of every operation that has one and another
access than `Read` in the same two places as "Operation routes", so a feature
gets a route that writes by offering an operation, and no such route is named in
the server's code.

GET SHALL give `{"token": <the "Write token" of taps>}`, and refuse a foreign
`Origin` as "Taps over HTTP" does. POST SHALL run the operation as
`Caller::Person`, after these checks in this order:

1. The "Write proof", else 403 with `{"error":"write request refused"}`.
2. The body is a JSON object of at most 1 MiB, else 400 with the text "Tap
   bodies" gives.

The input is the body's members, and the path's parameters over them. The call
SHALL wait for the project's turn to write, as an upload of plan files does, and
the answer is that of "JSON answers". An operation with `Local` is refused by
dispatch.

#### Scenario: A write by an operation
- **WHEN** a client reads the token at `/api/start` and `/p/box/api/lists/a/items` and posts the row's body with a proof to the row's path, over a feature with `start` at `start` with `Plan`, `add` at `lists/{list}/items` with `Human` and `stay` at `stay` with `Local`, which answers with its operation and input and refuses the title `no` as a conflict
- **THEN** both tokens are the same 64 hex digits, and the row's answer comes:

| Path | Body | Answer |
|---|---|---|
| `/api/start` | `{"title":"New"}` | 200, `start` with `{"title":"New"}` |
| `/p/box/api/lists/a%20b/items` | `{"list":"other","text":"x"}` | 200, `add` with `{"list":"a b","text":"x"}` |
| `/api/start` | `{"title":"no"}` | 409 with the feature's text |
| `/api/start` | `[]` | 400 `body must be a JSON object` |
| `/api/start` | `{` | 400 `body is not valid JSON` |
| `/api/start` | more than 1 MiB | 400 `body does not read` |
| `/api/stay` | `{}` | 403 `not allowed: stay` |

#### Scenario: Refused writes of an operation
- **WHEN** a client posts with a proof to the path of an operation with `Read`, to `/api/start/more`, `/api/lists/a`, `/api/lists/a/others` and `/p/other/api/start`; then sends PUT to `/api/start`, a POST there with another token, and a GET there with the `Origin` `https://evil.example`
- **THEN** the posts get 405 with `Allow: GET, HEAD`, the PUT 405 with `Allow: GET, HEAD, POST`, and the last two 403 with `write request refused` and `request refused`

#### Scenario: A write waits for a tap
- **WHEN** a tap's command runs until the test lets it go on, and a write by an operation comes meanwhile
- **THEN** the write runs after the tap's command ends, and both get 200
