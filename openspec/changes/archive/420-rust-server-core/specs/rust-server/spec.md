# Spec Delta: rust-server

## Purpose
The server answers requests about one project over HTTP on this machine: `http` translates, `dispatch` is the one door to the features, and the features come from the registry the CLI passes in (ADR 034). It holds no logic about changes, tasks or gates.

## ADDED Requirements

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
holds `allowed_hosts` and `max_calls`. `start` SHALL be the only place in
osq that builds an async runtime, so a command that does not serve starts
none. Each call into `Dispatch` SHALL run on a thread that may block, at
most `max_calls` at once, and the rest SHALL wait. `address()` gives the
bound address, and `run_until_signal(self, ready)` listens for SIGINT and
SIGTERM, then calls `ready`, and returns after the first signal, without
waiting for calls that still run.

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
2. The method is GET or HEAD. Otherwise the answer is 405 with
   `{"error":"method not allowed"}` and `Allow: GET, HEAD`.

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
The server SHALL answer the path of every operation that has one, under
`/p/<project>/api/` for its project and, for the first project, also under
`/api/`, as TypeScript's local server does. It SHALL run the operation as
`Caller::Visitor`, with the path's parameters, percent-decoded, as the
members of the input. A query string is ignored. Every other path SHALL be
404 with `{"error":"not found"}`. No route names an operation or a feature
in the server's code.

#### Scenario: Paths of an operation
- **WHEN** a server for the project `box` gets a GET of the row's path, over a feature that offers `echo` at `echo/{word}` and `hidden` with no path, both with `Read`, and `plan` at `plan` with `Plan`, and answers with its call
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
| `/` | 404 | `{"error":"not found"}` |
| `/api/plan` | 403 | `{"error":"not allowed: plan"}` |

#### Scenario: HEAD request
- **WHEN** a client sends HEAD to a path the server answers and to one it does not
- **THEN** each answer has the status and headers of GET and no body

### Requirement: JSON answers
Every answer SHALL be JSON on one line with `Content-Type: application/json;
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

1. read the arguments, none or `--port` and a port, and fail with
   `FeatureError::usage` before anything is read: `the port must be an
   integer from 0 through 65535` for another port, `expected [--port
   <port>]` for anything else;
2. read the config with rust-config `load_config`;
3. refuse a root with no `openspec` folder with `no openspec folder in
   <root>; run osq init first`;
4. bind `127.0.0.1` on the port, or fail with `cannot listen on
   127.0.0.1:<port>: <error>`;
5. start the server for `Project::at(<root>)` with `serve.allowedHosts` and
   `serve.maxCalls`, print `http://127.0.0.1:<bound port>/` and a newline on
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
