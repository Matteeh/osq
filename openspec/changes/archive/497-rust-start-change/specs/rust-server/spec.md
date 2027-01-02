# rust-server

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

## ADDED Requirements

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
