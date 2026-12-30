## ADDED Requirements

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

## MODIFIED Requirements

### Requirement: HTTP server
`HttpServer::start(listener: TcpListener, dispatch: Dispatch, settings:
HttpSettings) -> io::Result<HttpServer>` SHALL answer on the listener it is
given, on threads of its own, until the server is dropped. `HttpSettings`
holds `allowed_hosts` and `max_calls`. `start` SHALL be the only place in
osq that builds an async runtime, so a command that does not serve starts
none. Each call into `Dispatch` SHALL run on a thread that may block, at
most `max_calls` at once, and the rest SHALL wait. `address()` gives the
bound address, `announcer()` the `Announcer` of "Change events", and
`run_until_signal(self, ready)` listens for SIGINT and
SIGTERM, then calls `ready`, and returns after the first signal, without
waiting for calls that still run.

#### Scenario: Calls at once
- **WHEN** a server with `max_calls` 2 gets six requests at the same time for an operation that takes 150 milliseconds and counts how many of it run
- **THEN** every request is answered with 200, and exactly 2 ran at once at most

### Requirement: Operation routes
The server SHALL answer the path of every operation that has one, under
`/p/<project>/api/` for its project and, for the first project, also under
`/api/`, as TypeScript's local server does. It SHALL run the operation as
`Caller::Visitor`, with the path's parameters, percent-decoded, as the
members of the input. A query string is ignored. Besides `events`, which
"Change events" answers in the same two places, every other path SHALL be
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
Every answer but the stream of "Change events" SHALL be JSON on one line with `Content-Type: application/json;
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
   `serve.maxCalls`, then "Project watch", or fail with `cannot watch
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
