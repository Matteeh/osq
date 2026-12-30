# Spec Delta: rust-server

## MODIFIED Requirements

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

## ADDED Requirements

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
