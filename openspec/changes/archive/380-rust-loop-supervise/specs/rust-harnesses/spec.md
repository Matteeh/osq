## ADDED Requirements

### Requirement: Process groups
The process runner of `osq-kernel-harnesses` SHALL start every program as
the leader of a new process group whose id is the program's pid, and every
`SIGTERM` and `SIGKILL` it sends, for a timeout, a stop after a line or a
stall, SHALL go to that whole group, as ADR 032 section 3 decides. When the
program exits, the runner SHALL send `SIGKILL` to its group once, so no
process the program started outlives the run. A group already gone is not
an error.

#### Scenario: A group dies with its program
- **WHEN** `run_process` runs `/bin/sh -c` with each row's script in a new temporary folder, where the script starts a child shell that writes its pid to `child.pid` and ignores `SIGTERM`, using `sleep` in a counted loop of at most 10 seconds, with a `kill_grace` of 300 milliseconds and the row's timeout
- **THEN** the run returns in under 5 seconds with the row's timed-out flag, and within one more second no process with the pid in `child.pid` is alive:

| Script ends | Timeout | Timed out |
|---|---|---|
| by waiting in its own counted `sleep` loop | 300 ms | true |
| at once after starting the child | none | false |

### Requirement: Process stall
`run_process_watched(spec, watch, on_line)` in `osq-kernel-harnesses`
SHALL run one program as `run_process_until` does, with `watch` a
`ProcessWatch` holding `stall: Option<Duration>` and `record:
Option<PathBuf>`, deriving `Debug`, `Clone`, `Default`, `PartialEq` and
`Eq`. When `stall` is set and the program writes no stdout line for that
long, counted from its start and then from its last line, a blank line
included, the runner SHALL send `SIGTERM` to its group, then `SIGKILL`
when the program still runs `spec.kill_grace` later. The outcome's
`stalled` SHALL then be true and `timed_out` false, with the program's
exit code, or `1` when a signal ended it. A timeout that passes first
times the run out as before, and `stalled` stays false. Every other run
has `stalled` false. `run_process_until` SHALL behave as
`run_process_watched` with `ProcessWatch::default()`.

#### Scenario: Stalls by output
- **WHEN** `run_process_watched` runs `/bin/sh -c` with each row's script, every loop counted and ending within 10 seconds, with a `kill_grace` of 300 milliseconds, a stall of 500 milliseconds and the row's timeout
- **THEN** the outcome has the row's stalled and timed-out flags, and the run returns in under 5 seconds:

| Script | Timeout | Stalled | Timed out |
|---|---|---|---|
| `echo started; i=0; while [ $i -lt 100 ]; do sleep 0.1; i=$((i+1)); done` | none | true | false |
| `i=0; while [ $i -lt 10 ]; do echo tick; sleep 0.2; i=$((i+1)); done` | none | false | false |
| `echo started; i=0; while [ $i -lt 100 ]; do sleep 0.1; i=$((i+1)); done` | 200 ms | false | true |
| `trap '' TERM; echo started; i=0; while [ $i -lt 100 ]; do sleep 0.1; i=$((i+1)); done` | none | true | false |

### Requirement: Process records
When `watch.record` is set, the runner SHALL write the record file there
right after the program starts, through rust-storage `write_durable`,
creating its folder: the compact JSON object `{"pid":<pid>,"pgid":<pid>,
"startTicks":<ticks>}` and `\n`, where `<ticks>` is field 22 of
`/proc/<pid>/stat`, the process start time in clock ticks since boot, or
`null` when that file cannot be read. The runner SHALL remove the record
when the run ends, and a record it cannot write SHALL fail nothing.

`read_process_record(path: &Path) -> Option<ProcessRecord>` SHALL read
such a file, giving none for a missing or unreadable file or one that is
not such an object. `ProcessRecord` SHALL hold `pid: u32`, `pgid: u32` and
`start_ticks: Option<u64>`.

#### Scenario: Record while running
- **WHEN** `run_process_watched` runs `/bin/sh -c 'echo started; i=0; while [ $i -lt 20 ]; do sleep 0.1; i=$((i+1)); done'` with a record path under a new temporary folder, and a thread reads the record after the line `started` arrives
- **THEN** `read_process_record` gives a record whose `pid` and `pgid` both equal the program's pid and whose `start_ticks` is some, and after the run returns the record file is gone

#### Scenario: Record files
- **WHEN** `read_process_record` reads each row's file
- **THEN** it gives the row's result:

| File | Result |
|---|---|
| `{"pid":42,"pgid":42,"startTicks":9001}\n` | pid 42, pgid 42, start ticks 9001 |
| `{"pid":42,"pgid":40,"startTicks":null}\n` | pid 42, pgid 40, no start ticks |
| `{"pid":42}\n` | none |
| `not json\n` | none |
| missing | none |

### Requirement: Process record liveness
`process_record_alive(proc_root: &Path, record: &ProcessRecord) -> bool`
in `osq-kernel-harnesses` SHALL be true exactly when
`<proc_root>/<pid>/stat` reads and, when the record has start ticks, that
file's field 22 equals them, so a pid the system has given to another
process counts as gone. It reads the stat file as rust-harnesses "Process
table" does, and tests drive it with a fake proc root.

#### Scenario: Liveness by the proc table
- **WHEN** `process_record_alive` reads a fake proc root holding `42/stat` with start ticks `9001` for each row's record
- **THEN** it gives the row's result:

| Record | Alive |
|---|---|
| pid 42, start ticks 9001 | true |
| pid 42, start ticks 1234 | false |
| pid 42, no start ticks | true |
| pid 43, start ticks 9001 | false |

### Requirement: Pi stall
`PiHarness::start` SHALL run pi through `run_process_watched` with the
request's `stall` and `record`, as rust-runners "Supervision settings"
gives them. A stalled run SHALL give a `HarnessExit` with `timed_out`
true, `stalled` true and the error `stalled: no output for <n> seconds`,
with `<n>` the stall in whole seconds; every other exit has `stalled`
false.

#### Scenario: Stalled pi
- **WHEN** a pi harness runs the committed fake pi's `hang` mode, which writes nothing for up to 10 seconds, with a stall of 1 second and no timeout
- **THEN** `start` gives `timed_out` true, `stalled` true and the error `stalled: no output for 1 seconds`, in under 5 seconds

## MODIFIED Requirements

### Requirement: Process runner
`run_process(spec, on_line)` in `osq-kernel-harnesses` SHALL start
`spec.program` with `spec.args`, in the folder `spec.cwd`, with exactly
the variables in `spec.env` and no other variable of the calling
process (ADR 007), with stdin closed and stdout and stderr read by the
runner. `spec` is a `ProcessSpec` with the fields `program`, `args`,
`cwd`, `env` (a `BTreeMap<String, String>`), `timeout` (an
`Option<Duration>`, `None` for no timeout) and `kill_grace` (a
`Duration`). `on_line` is a `&mut dyn FnMut(&str)`.

- Each stdout line SHALL be passed to `on_line` on the calling thread,
  in the order the program wrote them, while the program runs, without
  its `\n`. A line that is empty or holds only whitespace SHALL NOT be
  passed. A last line with no `\n` SHALL be passed. Bytes that are not
  UTF-8 are replaced, as `String::from_utf8_lossy` does.
- Stderr SHALL be collected whole into the outcome's `stderr`, read
  while the program runs so a full pipe never blocks it.
- The program SHALL start as the leader of its own process group, and
  every signal the runner sends SHALL go to that whole group, as rust-harnesses
  "Process groups" says.
- When `timeout` is set and the program still runs that long after it
  started, the runner SHALL ask its group to stop with `SIGTERM`, and SHALL
  kill the group with `SIGKILL` when the program still runs `kill_grace`
  later. The run then counts as timed out.
- After the program exits, the runner SHALL wait at most `kill_grace`
  for its stdout to close, so a background child that keeps stdout open
  does not hold the run.

The result SHALL be a `ProcessOutcome` with `exit_code` (an `i32`),
`timed_out`, `stalled`, as rust-harnesses "Process stall" says, and
`stderr`. A run that did not time out has the program's
exit code, or `1` when a signal ended it. A timed-out run has the
program's exit code when it has one other than `0`, and `124`
otherwise. A program that cannot be started SHALL be
`ProcessError::Spawn { program, message }`, with `message` the
operating system's error text, and `on_line` is never called.

#### Scenario: Runs of small scripts
- **WHEN** `run_process` runs `/bin/sh` with the arguments `-c` and each script below, in a new temporary folder, with the row's environment, a `kill_grace` of 300 milliseconds and the row's timeout
- **THEN** `on_line` receives the row's lines in order, the outcome has the row's exit code and timed-out flag, and each run returns in under 5 seconds:

| Script | Environment | Timeout | Lines | Exit code | Timed out |
|---|---|---|---|---|---|
| `printf 'one\ntwo\n'` | none | none | `one`, `two` | 0 | false |
| `exit 7` | none | none | none | 7 | false |
| `printf 'a\n\n   \nb'` | none | none | `a`, `b` | 0 | false |
| `printf '%s\n' "${OSQ_PROBE-unset}" "${CARGO_MANIFEST_DIR-unset}"` | `OSQ_PROBE=probe` | none | `probe`, `unset` | 0 | false |
| `kill -KILL $$` | none | none | none | 1 | false |
| `trap 'exit 0' TERM; echo started; i=0; while [ $i -lt 100 ]; do sleep 0.1; i=$((i+1)); done` | none | 300 ms | `started` | 124 | true |
| `trap 'echo stopping; exit 3' TERM; echo started; i=0; while [ $i -lt 100 ]; do sleep 0.1; i=$((i+1)); done` | none | 300 ms | `started`, `stopping` | 3 | true |
| `trap '' TERM; echo started; i=0; while [ $i -lt 100 ]; do sleep 0.1; i=$((i+1)); done` | none | 300 ms | `started` | 124 | true |
| `(sleep 10) & echo done` | none | none | `done` | 0 | false |

#### Scenario: Stderr, folder and stop timing
- **WHEN** `run_process` runs `/bin/sh -c 'echo err >&2; pwd -P; exit 2'` in a new temporary folder with no variables, and runs the `trap 'echo stopping; exit 3' TERM` row above with a `kill_grace` of 5 seconds
- **THEN** the first outcome has exit code 2 and `stderr` `err\n`, and its one line is the folder's canonical path; the second returns in under 5 seconds, since the program stopped on `SIGTERM` before the grace passed

#### Scenario: Program that cannot start
- **WHEN** `run_process` runs the program `/nonexistent/osq-program`
- **THEN** it returns `ProcessError::Spawn` naming `/nonexistent/osq-program`, and `on_line` is never called
