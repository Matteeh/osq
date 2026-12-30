# Spec Delta: rust-watch

## MODIFIED Requirements

### Requirement: Watch command
`WatchFeature` in `osq-feature-watch` SHALL implement core's `Feature`
with the name `watch` and two commands, "Server command" and `watch`, which comes
first, in the group
`CommandGroup::SetupAndRunning`, whose summary is `run the loop that runs
approved changes` and whose usage is `[--background | --stop]`, with the
options `--background`, described `run the loop as a background service`,
and `--stop`, described `stop the background service`.
`WatchFeature::new(registry: Registry) -> WatchFeature` SHALL take the
rust-loop `Registry` the loop builds its features with, which the app
gives, so the feature calls no other feature (ADR 022).
`with_program(self, program: impl Into<PathBuf>) -> Self` SHALL set the
`osq` program the service starts and reads for a new build, by default
`std::env::current_exe()`, and `with_home(self, home: impl Into<PathBuf>)
-> Self` the home folder of the records, by default the `HOME` variable.
Tests set both; the app sets neither.

`run` SHALL read the arguments as one mode, and fail any other argument
list with `FeatureError::usage("watch", "expected [--background |
--stop]")` before it reads or writes anything, and another command with
`FeatureError::unknown_command`:

| Arguments | Mode |
|---|---|
| none | the loop, in a terminal |
| `--worker` | the loop, under the supervisor |
| `--supervisor` | the supervisor |
| `--background` | start the service |
| `--stop` | stop the service |

`--worker` and `--supervisor` are how the service starts its own
processes; they are in neither the usage nor the options. Then, in this
order, each failing with `FeatureError::failed("watch", <message>)`:

1. the home folder: with none set and no `HOME`, `HOME is not set`;
2. the config, through rust-config `load_config` of the root: the error's
   text;
3. for every mode but stop, a root with no `openspec` folder: `no openspec
   folder in <root>; run osq init first`, having written nothing, so the
   loop never starts on a folder that is no project;
4. for every mode but stop, the program: `cannot find the osq program:
   <error>`.

It SHALL then run the mode with the root, the watch state folder
`watch_state_dir(root, home)`, its log `watch.log` there, the program, the
registry and the config. A stale record needs no cleanup: every reader
counts one only while its pid is alive.

A loop in a terminal and a service start SHALL first refuse while a live
record holds the project, read with rust-storage `read_watch_state`, so
one project never has two loops (ADR 012 section 4), with TypeScript's
texts: for a live service, `osq watch is already running in the
background (pid <pid>). Log: <log>. Stop it with osq watch --stop`;
otherwise for a live watcher, `osq watch is already running in a terminal
(pid <pid>)`. The records are TypeScript's, so a TypeScript watcher and a
Rust loop refuse each other too.

#### Scenario: Watch feature commands
- **WHEN** a test reads the name and commands of `WatchFeature::new` with a registry that gives no feature
- **THEN** the name is `watch` and the commands are the one of "Server command" after a `Command` named `watch` in the group `SetupAndRunning` with the summary `run the loop that runs approved changes`, the usage `[--background | --stop]` and the options `--background` and `--stop` with their descriptions

#### Scenario: Watch argument errors
- **WHEN** the feature, with a scratch home, runs `watch` with the row's arguments on a new empty scratch folder
- **THEN** it fails with a `Usage` error displayed `usage of watch: expected [--background | --stop]`, and the folder and the home are still empty:

| Arguments |
|---|
| `--once` |
| `--background`, `--stop` |
| `--stop`, `--stop` |
| `--worker`, `--background` |
| `x` |

#### Scenario: Watch on a folder that is no project
- **WHEN** the feature, with a scratch home and a program path, runs `watch` with the row's arguments on the row's scratch folder
- **THEN** it fails with a `Failed` error for the command `watch` with the row's message, and the home is still empty:

| Folder | Arguments | Message |
|---|---|---|
| empty | none | `no openspec folder in <root>; run osq init first` |
| empty | `--worker` | `no openspec folder in <root>; run osq init first` |
| empty | `--supervisor` | `no openspec folder in <root>; run osq init first` |
| empty | `--background` | `no openspec folder in <root>; run osq init first` |
| `openspec/` and `osq.toml` holding `maxConcurrency = 0` | none | `maxConcurrency must be a positive integer` |

#### Scenario: Loop refused while a record is live
- **WHEN** the feature runs `watch` with no argument on a scratch project whose watch state folder holds the row's records, each naming the test process's own pid
- **THEN** it fails with a `Failed` error with the row's message, and writes no file:

| Records | Message |
|---|---|
| `service.json` with the log `/l/watch.log` | `osq watch is already running in the background (pid <pid>). Log: /l/watch.log. Stop it with osq watch --stop` |
| `watcher.json` | `osq watch is already running in a terminal (pid <pid>)` |
| both | the service's message |

### Requirement: Restart rule
`next_restart(supervised: Supervised, exit: &LoopExit, ran: Duration, delay: Duration, watch:
&WatchConfig) -> Restart` in `osq-feature-watch` SHALL decide, with no IO,
what the supervisor does after its loop ends, as ADR 012 section 1 says.
`Supervised` SHALL be `Loop` or `Server`, exported from the crate root, and a
server's lines say `server` where the ones below say `loop`.
`LoopExit` SHALL be `Code(i32)`, `Signal(i32)` or `NotStarted(String)`, a
loop that could not be started with the error's text, and `Restart` SHALL
hold `wait: Duration`, `next_delay: Duration` and `line: String`; both
derive `Debug`, `Clone`, `PartialEq` and `Eq`.

- `Code(75)`, a new build: `wait` zero, `next_delay`
  `watch.restart_delay`, and the line `new osq build; restarting the
  loop`.
- Anything else: `wait` is `delay`, or `watch.restart_delay` when `ran`
  is longer than `watch.restart_max_delay`, a healthy run; `next_delay`
  is twice `wait`, at most `watch.restart_max_delay`; and the line is
  `<what>; restarting in <wait in whole seconds>s`, where `<what>` is
  `loop exited with <code>`, `loop exited with signal <number>` or `loop
  could not start: <text>`.

#### Scenario: Restart table
- **WHEN** `next_restart` runs for a `Loop` with the default `WatchConfig`, whose restart delay is 5 seconds and maximum 300 seconds, and the row's exit, run time and delay
- **THEN** it gives the row's wait, next delay and line:

| Exit | Ran | Delay | Wait | Next delay | Line |
|---|---|---|---|---|---|
| `Code(75)` | 1 s | 40 s | 0 s | 5 s | `new osq build; restarting the loop` |
| `Code(1)` | 1 s | 5 s | 5 s | 10 s | `loop exited with 1; restarting in 5s` |
| `Code(1)` | 1 s | 160 s | 160 s | 300 s | `loop exited with 1; restarting in 160s` |
| `Code(1)` | 1 s | 300 s | 300 s | 300 s | `loop exited with 1; restarting in 300s` |
| `Code(0)` | 301 s | 160 s | 5 s | 10 s | `loop exited with 0; restarting in 5s` |
| `Code(1)` | 300 s | 160 s | 160 s | 300 s | `loop exited with 1; restarting in 160s` |
| `Signal(9)` | 1 s | 5 s | 5 s | 10 s | `loop exited with signal 9; restarting in 5s` |
| `NotStarted("no such file")` | 0 s | 5 s | 5 s | 10 s | `loop could not start: no such file; restarting in 5s` |

#### Scenario: Restart lines of a server
- **WHEN** `next_restart` runs for a `Server` with `Code(75)`, `Code(1)`, `Signal(9)` and `NotStarted("no such file")`, and the delay 5 seconds
- **THEN** the lines are `new osq build; restarting the server`, `server exited with 1; restarting in 5s`, `server exited with signal 9; restarting in 5s` and `server could not start: no such file; restarting in 5s`

## ADDED Requirements

### Requirement: Server command
`WatchFeature` SHALL also list the command `server`, in the group
`CommandGroup::SetupAndRunning`, with the access `Local`, the summary `run the
dashboard for other machines, and the loop, in the background`, the usage
`start | stop`, and the arguments `start`, described `start the server, and the
loop when none runs`, and `stop`, described `stop the server and the background
loop`.

It SHALL take one argument: `start` is "Server start", `stop` is "Server stop",
and `--supervisor`, which is in neither the usage nor the arguments, is "Server
supervisor". Anything else SHALL fail with
`FeatureError::usage("server", "expected start or stop")` before it reads or
writes anything. The home, the config, the project and the program are read and
refused as "Watch command" says, and every failure names the command `server`.

#### Scenario: Server arguments
- **WHEN** `server` runs with no argument, `restart`, `start stop` or `start x`, and then with `start`, in a project whose config does not parse
- **THEN** the first four give `usage of server: expected start or stop`, and the last fails with a text that starts with `server failed: `

### Requirement: Server records
`write_server_record(dir, pid, started_ms, log, url)` SHALL write `server.json`
as "Watch records" writes the others, with exactly the keys `pid`, `startedAt`,
`log` and `url`, so TypeScript's server and Rust's refuse each other.
`record_names_pid` and `remove_watch_record` take the name `server` too.

#### Scenario: Written server record
- **WHEN** a test writes a record with the pid 7, the time 1793872800000, the log `/l/server.log` and the address `http://u/`
- **THEN** `server.json` is `{"log":"/l/server.log","pid":7,"startedAt":"2026-11-05T10:00:00.000Z","url":"http://u/"}` and a newline

### Requirement: Server start
`server start` SHALL refuse a live server, read with rust-storage "Server
record", with `osq server is already running (pid <pid>). Log: <log>. Stop it
with osq server stop`, and a port it cannot listen on with `cannot listen on
127.0.0.1:<port>: <error>`, so that a start never says it runs when another
program has the port. Then, only when the project has neither a live service nor
a live watcher, it SHALL do what `watch --background` does.

Then it SHALL start the program with `server --supervisor`, as "Background
start" starts the watch service's, with `server.log` in the watch state folder
as its log, or fail with `cannot start the server: <error>`. The output SHALL be
the watch service's line, when it was started, and `osq server is running in the
background (pid <pid>) at http://127.0.0.1:<port>/p/<project>/. Log: <log>`. It
writes no record.

#### Scenario: Server starts
- **WHEN** `server start` runs with a fake program in a project with no record, with a live watcher and with a live service
- **THEN** the first starts `watch --supervisor` and `server --supervisor` and prints both lines, with the project's address, and the server's output goes to `server.log`; the others start only `server --supervisor` and print only its line

#### Scenario: Server start refused
- **WHEN** `server start` runs with a live server, with another program on the port, and with a program that does not exist
- **THEN** each fails with its text, and nothing started

### Requirement: Server stop
`server stop` SHALL remove the live server's record, and wait up to
`watch.stopWaitSeconds` for its supervisor to end. It prints `osq server stopped
(pid <pid>)`, or `osq server is stopping after its running action (pid <pid>)`
when it has not ended by then, and never sends it a signal, so no command is cut
off. With no live server it prints `osq server is not running`. Then it SHALL do
what `watch --stop` does and print that line.

#### Scenario: Server stops
- **WHEN** `server stop` runs with no server, with a stand-in that ends when the record is gone, and with one that works longer than the wait
- **THEN** each prints its line and then that osq watch is not running in the background, the record is gone, and both stand-ins end by themselves

### Requirement: Server supervisor
`server --supervisor` SHALL write its `server.json` and then keep one
`serve --server` running as "Watch supervisor" keeps the loop, with the record
`server`, the log `server.log`, and lines for a `Server`. When its record no
longer names it, it SHALL wait for the server to end by itself instead of
killing it: the server reads the same record.

#### Scenario: Server supervisor waits for its server
- **WHEN** the supervisor runs a fake server that ends with 75 the first time, and the second time works for half a second after the record is gone, and a test removes the record
- **THEN** the log has the new build's line for the server, the record named the supervisor and the address, and the supervisor returns only after the server ended by itself
