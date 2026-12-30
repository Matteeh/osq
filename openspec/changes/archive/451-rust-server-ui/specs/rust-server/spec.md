# Spec Delta: rust-server

## MODIFIED Requirements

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

### Requirement: Operation routes
The server SHALL answer the path of every operation that has one, under
`/p/<project>/api/` for its project and, for the first project, also under
`/api/`, as TypeScript's local server does. It SHALL run the operation as
`Caller::Visitor`, with the path's parameters, percent-decoded, as the
members of the input. A query string is ignored. Besides `events` and
`actions/{change}`, which "Change events" and "Taps over HTTP" answer in the
same two places, "Dashboard pages"
SHALL answer every other path. No route names an operation or a feature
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
| `/other.js` | 404 | `{"error":"not found"}` |
| `/api/plan` | 403 | `{"error":"not allowed: plan"}` |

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

## ADDED Requirements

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
