# rust-watch Specification

## Purpose
The watch feature runs the Rust loop for one project: in the foreground, or in the background under its own supervisor, which restarts the loop after a crash or a new build, as ADR 032 section 6 carries ADR 012's watch service over. It holds the service's records, log, restart rule and command, as ADR 022 says; the loop itself is the loop kernel's.

## Requirements

### Requirement: Code ownership
<!-- source: crates/features/watch/** -->
The rust-watch capability SHALL own the `osq-feature-watch` crate: its
manifest, its source, its tests and their fixtures.

#### Scenario: Watch crate ownership
- **WHEN** file ownership is resolved for the watch feature
- **THEN** system maps `crates/features/watch/**` to rust-watch

### Requirement: Watch records
`osq-feature-watch` SHALL write the two records TypeScript's watch service
writes, in the project's watch state folder, rust-storage
`watch_state_dir(root, home)`, so rust-storage `read_watch_state`, Rust
status and TypeScript's `osq watch` and `osq status` read them as they are
(ADR 012 section 3). Each record is one line of compact JSON and `\n`,
written through rust-storage `write_durable` after creating the folder,
and a timestamp is epoch milliseconds written in the fixed form
`YYYY-MM-DDTHH:MM:SS.mmmZ` in UTC.

- `write_service_record(dir: &Path, pid: u32, started_ms: i64, log: &Path)
  -> io::Result<()>` SHALL write `<dir>/service.json`, an object with
  exactly `pid`, `startedAt` and `log`, the log's path as text.
- `write_watcher_record(dir: &Path, pid: u32, mode: WatcherMode,
  started_ms: i64) -> io::Result<()>` SHALL write `<dir>/watcher.json`,
  an object with exactly `pid`, `mode` (`background` or `terminal`, from
  rust-storage `WatcherMode`), `version` (the `osq-feature-watch` package
  version), `commit` (the text `rust`, since the Rust binary carries no
  commit), `startedAt` and `waiting` (`null`).
- `record_names_pid(dir: &Path, name: &str, pid: u32) -> bool` SHALL be
  true exactly when `<dir>/<name>.json` reads and parses as a JSON object
  whose `pid` is that number.
- `remove_watch_record(dir: &Path, name: &str, pid: u32) ->
  io::Result<bool>` SHALL remove `<dir>/<name>.json` and give `true` only
  when `record_names_pid` holds for it; otherwise it leaves every file and
  gives `false`.

#### Scenario: Written records read back
- **WHEN** a test writes each row's record into `watch_state_dir` of a scratch project and a scratch home, with the test process's own pid and `1793872800000`, and reads `read_watch_state`
- **THEN** it gives the row's record, and the file ends with `\n` and holds one line:

| Call | Read back |
|---|---|
| `write_service_record` with the log `<dir>/watch.log` | a service with that pid, `started_at` `2026-11-05T10:00:00.000Z` and that log |
| `write_watcher_record` with `WatcherMode::Terminal` | a watcher with that pid, `Terminal`, the crate's version, commit `rust`, `started_at` `2026-11-05T10:00:00.000Z` and no waiting |
| `write_watcher_record` with `WatcherMode::Background` | the same with `Background` |

#### Scenario: Records name a pid
- **WHEN** `<dir>/service.json` holds the row's text, and a test calls `record_names_pid` and then `remove_watch_record`, both with the name `service` and pid 42
- **THEN** they give the row's results, and the file is gone exactly when the removal gave `true`:

| File | Names | Removed |
|---|---|---|
| `{"pid":42,"startedAt":"s","log":"l"}\n` | true | true |
| `{"pid":43,"startedAt":"s","log":"l"}\n` | false | false |
| `{"pid":"42"}\n` | false | false |
| `not json\n` | false | false |
| missing | false | false |

### Requirement: Watch log
`append_watch_log(log: &Path, max_bytes: u64, now_ms: i64, message: &str)
-> io::Result<()>` in `osq-feature-watch` SHALL append one line to the
service's log, `<utc of now_ms> <message>\n` with the timestamp in the
fixed form of "Watch records", creating the log's folder and the file when
missing. Before it appends, a log larger than `max_bytes` SHALL be renamed
to the same path with `.1` added, replacing an older one, so the log and
its one older copy are capped by size from config (ADR 012 section 3).

#### Scenario: Log lines
- **WHEN** a test calls `append_watch_log` twice on `<scratch>/state/watch.log`, which does not exist, with `max_bytes` 1000, `1793872800000` and the messages `one` and `two words`
- **THEN** the file holds `2026-11-05T10:00:00.000Z one\n2026-11-05T10:00:00.000Z two words\n`

#### Scenario: Log cap
- **WHEN** `watch.log` holds the row's bytes, `watch.log.1` holds `old\n`, and a test calls `append_watch_log` with `max_bytes` 10 and the message `m` at `1793872800000`
- **THEN** the two files hold the row's texts:

| `watch.log` before | `watch.log` after | `watch.log.1` after |
|---|---|---|
| ten bytes, `123456789\n` | `123456789\n2026-11-05T10:00:00.000Z m\n` | `old\n` |
| eleven bytes, `1234567890\n` | `2026-11-05T10:00:00.000Z m\n` | `1234567890\n` |

### Requirement: Pass lines
`pass_lines(report: &PassReport) -> Vec<String>` in `osq-feature-watch`
SHALL give the log lines of one loop pass, rust-loop `PassReport`, and
nothing for a pass in which nothing happened, in this order:

1. for each of `lanes`: for each of its `errors`, `<folder> task <task>:
   <message>`, then `lane finished: <folder>`, or `lane failed:
   <folder>: <message>`;
2. for each of `reaped`: `reaped lock: <folder> task <task> (<reason>)`,
   with the dead reason's `as_str()`;
3. for each of `stopped`: `stopped stray group <pgid>: <folder> task
   <task>`;
4. for each of `worktrees`: its display;
5. for each of `started`: `started: <folder>`;
6. for each of `failures`: its display;
7. each of `warnings` as it is.

Conflicts, holds and busy changes give no line, since a pass reports them
again every time while they last and the change's events already hold them.

#### Scenario: Lines of a pass
- **WHEN** `pass_lines` reads a `PassReport` whose other fields are empty and which holds the lanes `001-a` finished with the error `run failed: no` of task `1` and `002-b` failed with `boom`, the reaped lock of `003-c` task `2` as `crashed`, the stopped group `4242` of `003-c` task `1`, the rebuilt worktree `/w/007-g` of `007-g`, the started folders `004-d` and `005-e`, the failure of feature `run` for the event `lock_reaped` and the change `003-c` with the message `no`, the warning `w`, one conflict and the busy folder `006-f`
- **THEN** it gives `001-a task 1: run failed: no`, `lane finished: 001-a`, `lane failed: 002-b: boom`, `reaped lock: 003-c task 2 (crashed)`, `stopped stray group 4242: 003-c task 1`, `recreated worktree /w/007-g for 007-g`, `started: 004-d`, `started: 005-e`, `run could not handle lock_reaped for 003-c: no` and `w`, in that order

#### Scenario: Lines of an empty pass
- **WHEN** `pass_lines` reads a `PassReport` that holds only its four steps, a poll and one busy folder
- **THEN** it gives no line

### Requirement: Build key
`build_key(program: &Path) -> Option<BuildKey>` in `osq-feature-watch`
SHALL read the installed `osq` program's file: `BuildKey` holds `len:
u64` and `modified: SystemTime` from its metadata, derives `Debug`,
`Clone`, `Copy`, `PartialEq` and `Eq`, and is none when the path is not a
file whose metadata reads. `build_changed(start: Option<&BuildKey>, now:
Option<&BuildKey>) -> bool` SHALL be true exactly when both are some and
differ, so a program that is missing for a moment while a build replaces
it is not a new build yet, and no build is waited on to settle (ADR 032
section 6).

#### Scenario: Build changes
- **WHEN** a test writes a scratch file holding `one`, reads its `build_key` as the start, does the row's step, reads `build_key` again and calls `build_changed` with the two
- **THEN** it gives the row's result:

| Step | Changed |
|---|---|
| nothing | false |
| rewrites the file holding `three` | true |
| sets the file's modified time one minute later, its bytes unchanged | true |
| removes the file | false |

#### Scenario: Build key of no file
- **WHEN** `build_key` reads a path that does not exist, and a folder, and `build_changed` is called with no start and the key of a file
- **THEN** both keys are none, and `build_changed` gives false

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

### Requirement: Watch loop
In the loop modes `WatchFeature` SHALL run the loop kernel's loop for the
root until a new build, as ADR 032 section 6 says:

1. In a terminal it refuses a live record as "Watch command" says. Under
   the supervisor it does not, since the service's own record holds the
   project.
2. It writes its watcher record with `write_watcher_record`, with this
   process's pid, the mode `terminal` or `background` and the time now,
   and reads the program's `build_key` as the start.
3. It builds rust-loop `Wake::watching(root)` and a `Loop` from a
   `LoopSetup` with the root, the registry and `LaneMode::UntilStopped`,
   and calls `Loop::run` with rust-loop `SystemClock`.
4. After each pass it appends each of `pass_lines` to the log with
   `append_watch_log`, `watch.log_max_bytes` and the time now; a line that
   cannot be written fails nothing. Then it stops the run when
   `build_changed` holds for the start and the program's key now, so the
   loop acts on a new build between passes only; or, under the
   supervisor, when `read_watch_state` gives no live service, since a loop
   whose supervisor is gone would never be restarted or stopped.
5. When the run ends it removes its watcher record with
   `remove_watch_record` and this process's pid. For a new build it
   appends the log line `new osq build; the loop stops` and gives
   `Output::with_code("osq watch stops: a new osq build replaced the
   running one\n", 75)`, the code the supervisor restarts on at once. For
   a supervisor that is gone it gives `Output::text("osq watch stops: its
   supervisor is gone\n")`. A `PassError`, or a `WakeError` from step 3,
   fails with `FeatureError::failed("watch", <the error's text>)`.

The loop never builds osq and never runs git itself; what a lane runs is
the run feature's. It prints nothing while it runs, since a feature's text
prints when its command returns; its lines are in the log. Stopping the
loop's process stops no task: a task runs in its own process group, and
the next loop adopts it (ADR 032 section 3).

#### Scenario: Loop stops for a new build
- **WHEN** a test runs `watch` with the row's arguments on a thread, with a scratch home, a scratch file as the program, a registry that gives no feature, and a scratch project holding `openspec/changes/` and `osq.toml` with `[watch]\npollSeconds = 1`, waits until `read_watch_state` gives a watcher, and then rewrites the program file with other bytes
- **THEN** the watcher it read has the test process's pid and the row's mode, the run returns within 10 seconds with code 75 and the text `osq watch stops: a new osq build replaced the running one\n`, `watcher.json` is gone, and `watch.log` ends with a line ending ` new osq build; the loop stops`:

| Arguments | Records before | Mode |
|---|---|---|
| none | none | `Terminal` |
| `--worker` | `service.json` naming the test process's own pid | `Background` |

#### Scenario: Worker without a supervisor stops
- **WHEN** a test runs `watch` with `--worker` on such a project and home with no record
- **THEN** it returns within 10 seconds with code 0 and the text `osq watch stops: its supervisor is gone\n`, and `watcher.json` is gone

#### Scenario: Loop logs its passes
- **WHEN** a test runs `watch` with no argument on a thread, on a scratch project with an approved `001-a` holding one task, with a registry whose `run` feature writes `.run/done/<task>` for the change, and rewrites the program file once `watch.log` holds a line ending ` lane finished: 001-a`
- **THEN** `watch.log` holds a line ending ` started: 001-a` before that line, every line starts with a timestamp in the fixed form, and the run returns with code 75

#### Scenario: Another record is not removed
- **WHEN** a test runs `watch` with no argument as in "Loop stops for a new build", replaces `watcher.json` with a record naming pid 1 once the loop wrote its own, and then rewrites the program file
- **THEN** the run returns with code 75 and `watcher.json` still names pid 1

### Requirement: Watch supervisor
In the supervisor mode `WatchFeature` SHALL keep one loop running for the
project, as ADR 012 section 1 and ADR 032 section 6 say:

1. It writes its service record with `write_service_record`, with this
   process's pid, the time now and the log. The supervisor alone writes
   that record.
2. It starts the loop: the program with the arguments `watch` and
   `--worker`, in the root, with no stdin and with stdout and stderr
   appended to the log, in the supervisor's own process group. A program
   that cannot be started is a `LoopExit::NotStarted` with the error's
   text.
3. While the loop runs it checks, every 100 milliseconds, whether the loop
   has ended and whether `record_names_pid` still holds for the service
   record and this process's pid.
4. When the loop ends it takes `next_restart` of the exit, how long the
   loop ran, the delay so far, `watch.restart_delay` at first, and the
   config's watch settings; appends the line to the log with
   `append_watch_log`; waits `wait`, still checking the record every 100
   milliseconds; and starts the loop again with `next_delay` as the
   delay.
5. As soon as the service record no longer names this process, it kills
   the loop it started, if one runs, waits for it and returns
   `Output::text("")`. Removing the record is how `osq watch --stop`
   stops the service, and a record another supervisor wrote ends this
   one, so a project keeps one supervisor.

The supervisor reads the config once, when it starts. It never builds osq
and never runs git, and it signals nothing but the loop it started.

#### Scenario: Supervisor restarts at once for a new build
- **WHEN** a test runs `watch` with `--supervisor` on a thread, with a scratch home, the crate's fake loop as the program and a scratch project whose fake-loop mode is `build`, so the fake loop exits 75 on its first two starts and then stays
- **THEN** within 3 seconds the fake loop has started three times with the arguments `watch --worker`, `service.json` names the test process's pid, and `watch.log` holds two lines ending ` new osq build; restarting the loop`; after the test removes `service.json`, the run returns `Output::text("")` within 3 seconds and the third loop's process is gone

#### Scenario: Supervisor backs off after a crash
- **WHEN** a test runs `watch` with `--supervisor` on a thread on a scratch project whose fake-loop mode is `crash`, so the fake loop exits 1 every time, and whose `osq.toml` holds `[watch]\nrestartDelaySeconds = 1\nrestartMaxDelaySeconds = 2`
- **THEN** the log's first line ends ` loop exited with 1; restarting in 1s`, the fake loop has started once 500 milliseconds after that line appears and twice within 3 seconds, the log's second line ends ` loop exited with 1; restarting in 2s`, and after the test removes `service.json` the run returns within 1 second, while the wait still has time to go

#### Scenario: Loop output goes to the log
- **WHEN** the supervisor runs on a scratch project whose fake-loop mode is `stay`, so the fake loop prints `loop says hello` and stays
- **THEN** `watch.log` holds the line `loop says hello`, and the fake loop ran in the project root

#### Scenario: Loop that cannot start
- **WHEN** the supervisor runs with a program path that does not exist, and `osq.toml` holds `[watch]\nrestartDelaySeconds = 1`
- **THEN** the log's first line holds ` loop could not start: ` and ends `; restarting in 1s`, and the run returns after the test removes `service.json`

#### Scenario: Replaced record ends the supervisor
- **WHEN** the supervisor runs in mode `stay`, and the test replaces `service.json` with a record naming pid 1
- **THEN** the run returns `Output::text("")` within 3 seconds, the fake loop's process is gone, and `service.json` still names pid 1

### Requirement: Background start
In the start mode `WatchFeature` SHALL start the supervisor detached from
the terminal, as ADR 012 section 1 says:

1. It refuses a live record as "Watch command" says.
2. It creates the watch state folder and opens the log for appending.
3. It starts the program with the arguments `watch` and `--supervisor`,
   in the root, with no stdin, with stdout and stderr appended to the
   log, and as the leader of a new process group, so the terminal's
   signals do not reach it, and does not wait for it. A program that
   cannot be started fails with `FeatureError::failed("watch", "cannot
   start the watch service: <error>")`.
4. It gives `Output::text("osq watch is running in the background (pid
   <pid>). Log: <log>\n")`, TypeScript's line, with the supervisor's pid.

It writes no record: the supervisor writes its own when it starts.

#### Scenario: Service start
- **WHEN** a test runs `watch` with `--background`, with a scratch home, the crate's fake supervisor as the program and a scratch project
- **THEN** it gives `osq watch is running in the background (pid <pid>). Log: <state>/watch.log\n`, and within 3 seconds the fake supervisor has recorded, in one complete line, that pid, the arguments `watch --supervisor` and the project root as its folder, `watch.log` holds its line `supervisor says hello`, and field 5 of `/proc/<pid>/stat`, its process group, is that pid

#### Scenario: Service start refused
- **WHEN** a test runs `watch` with `--background` on a scratch project whose watch state folder holds the row's record naming the test process's own pid, or with a program path that does not exist
- **THEN** it fails with a `Failed` error with the row's message, and the fake supervisor never starts:

| Case | Message |
|---|---|
| `service.json` with the log `/l/watch.log` | `osq watch is already running in the background (pid <pid>). Log: /l/watch.log. Stop it with osq watch --stop` |
| `watcher.json` | `osq watch is already running in a terminal (pid <pid>)` |
| a missing program, no record | starts with `cannot start the watch service: ` |

### Requirement: Background stop
In the stop mode `WatchFeature` SHALL stop the supervisor and its loop and
never a task, as ADR 032 section 6 says:

1. With no live service in `read_watch_state` it gives `Output::text("osq
   watch is not running in the background\n")`, TypeScript's line, and
   changes nothing.
2. Otherwise it removes the service record with `remove_watch_record` and
   the service's pid, which tells the supervisor to stop its loop and
   end, and checks every 50 milliseconds, for at most `watch.stop_wait`,
   whether rust-harnesses `process_record_alive` with `/proc` still holds
   for a `ProcessRecord` of that pid as pid and group with no start
   ticks.
3. When the supervisor ended in that time it gives `Output::text("osq
   watch stopped (pid <pid>)\n")`, TypeScript's line.
4. Otherwise it stops the supervisor's process group, which holds the
   supervisor and its loop, with rust-harnesses `stop_process_group`,
   `/proc`, that record and `timeouts.harness_kill_grace`, and gives
   `Output::text("osq watch did not stop within <stop wait in whole
   seconds>s and was stopped by signal (pid <pid>)\n")`.

A task runs in its own process group (ADR 032 section 1), so neither way
reaches it, and the next loop adopts it. Stop reads no `openspec` folder,
so it also works after a project's folder changed.

#### Scenario: Stop with no service
- **WHEN** a test runs `watch` with `--stop`, with a scratch home, on a new empty scratch folder
- **THEN** it gives `osq watch is not running in the background\n`, and the folder and the home are still empty

#### Scenario: Service stops
- **WHEN** a test starts the row's stand-in for a supervisor, a `/bin/sh` script in its own process group that the test waits on from a thread, and a second such script in its own group as a task's stand-in, writes `service.json` naming the supervisor stand-in, and runs `watch` with `--stop` on a project whose `osq.toml` holds the row's settings
- **THEN** it gives the row's text, `service.json` is gone, the supervisor stand-in has ended within one second after the run returns, and the task stand-in is still alive:

| Supervisor stand-in | Settings | Text |
|---|---|---|
| ignores `TERM`, and ends once `service.json` is gone, after writing the file `saw-stop` | `[watch]\nstopWaitSeconds = 5` | `osq watch stopped (pid <pid>)\n`, in under 3 seconds, with `saw-stop` written |
| waits in a counted `sleep` loop of at most 10 seconds and never reads the record | `[watch]\nstopWaitSeconds = 1` and `[timeouts]\nharnessKillGracePeriodMs = 300` | `osq watch did not stop within 1s and was stopped by signal (pid <pid>)\n` |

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
127.0.0.1:<port>: <error>; the server of another project may use it, so set another port under [serve.server] in osq.toml`, so that a start never says it runs when another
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
- **WHEN** `server stop` runs with no server, with a stand-in that ends when the record is gone, and with one that works at least three seconds longer than the wait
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
