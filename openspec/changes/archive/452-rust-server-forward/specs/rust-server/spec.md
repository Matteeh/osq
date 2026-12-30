# Spec Delta: rust-server

## MODIFIED Requirements

### Requirement: Request guard
Before a path is looked at, the server SHALL check two things, in this
order:

1. The request has exactly one `Host` header, and its value is
   `127.0.0.1:<port>`, `localhost:<port>` with the server's own port, or
   equal to an entry of `allowed_hosts`. Otherwise the answer is 403 with
   `{"error":"request refused"}`, for a read too, so a page of another site
   cannot read a project through a name it controls.
2. The method is GET or HEAD, or the one that the path below `/api/` or
   `/p/<project>/api/` takes for a write: POST for `actions/<change>`, and on a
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

### Requirement: Write token
Each `HttpServer` SHALL make one token for taps when it starts, and another for
"Commands from another machine" when it runs them: 32 bytes from the
operating system's random source, as 64 hex digits. Each SHALL be kept in memory
only, and SHALL never be logged or written to a file.

#### Scenario: A token for each start
- **WHEN** two servers start and a client reads a change's actions on each
- **THEN** both tokens are 64 hex digits, they differ, and the two halves of one differ too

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

## ADDED Requirements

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
