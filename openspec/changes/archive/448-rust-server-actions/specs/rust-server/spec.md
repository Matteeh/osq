# Spec Delta: rust-server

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
2. The method is GET or HEAD, or POST on a path of "Taps over HTTP".
   Otherwise the answer is 405 with `{"error":"method not allowed"}` and
   `Allow: GET, HEAD`, or `Allow: GET, HEAD, POST` on a path of "Taps over
   HTTP".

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
members of the input. A query string is ignored. Besides `events` and
`actions/{change}`, which "Change events" and "Taps over HTTP" answer in the
same two places, every other path SHALL be 404 with `{"error":"not found"}`. No route names an operation or a feature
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

## ADDED Requirements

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
Each `HttpServer` SHALL make one token when it starts: 32 bytes from the
operating system's random source, as 64 hex digits. It SHALL be kept in memory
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
3. No other tap runs on the project, else 409 with `{"error":"another action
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
A POST SHALL prove that it comes from osq's own page with all three of these:

- exactly one `Origin` header, which is `http://` or `https://` followed by a
  host that "Request guard" allows;
- a `Content-Type` whose media type is `application/json`, in any case and with
  any parameters;
- an `X-Osq-Token` header equal to the "Write token", compared in a time that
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
