## ADDED Requirements

### Requirement: Process follow
`follow_process(files: &ProcessFiles, record: &Path, limits: &FollowLimits,
on_line: &mut dyn FnMut(&str)) -> ProcessOutcome` in `osq-kernel-harnesses`
SHALL follow a program some earlier caller started with "Detached process",
reading only files, so a program outlives the osq that started it, as ADR
032 section 3 decides. `ProcessFiles` SHALL hold `stdout`, `stderr` and
`exit`, each a `PathBuf`, and `ProcessFiles::at(stem: &Path) -> ProcessFiles`
SHALL give the stem's text followed by `.jsonl`, `.stderr` and `.exit`.
`FollowLimits` SHALL hold `timeout: Option<Duration>`, `stall:
Option<Duration>`, `kill_grace: Duration` and `poll: Duration`.

It SHALL read the record with `read_process_record` once. The program has
ended when the record does not read, when `process_record_alive` with
`/proc` is false, or when its process is a zombie. Until then, every `poll`,
it reads the bytes `files.stdout` gained since its last read, from the
file's start on the first read. Each complete line, without its newline,
resets the stall clock, and each one that is not blank is given to
`on_line`. Once the program has ended it reads the rest, gives a last line
that has no newline the same way, and returns.

- The timeout counts from the record file's modified time, or from the call
  when the record file is missing. When it passes while the program runs,
  the follow sends `SIGTERM` to the recorded group, then `SIGKILL` after
  `kill_grace` to a group still alive, and the outcome is timed out.
- The stall counts from the later of that start and `files.stdout`'s
  modified time, then from each line. When it passes while the program
  runs, the group is stopped the same way and the outcome is stalled. A
  timeout that passes first wins, as "Process stall" says.
- A group is signalled only for a program this call saw running. When such
  a program ends, the follow sends `SIGKILL` to its group once, as "Process
  groups" says. A record whose program had already ended when the call
  began is never signalled, since its group id may name another group by
  then.

The outcome's `exit_code` SHALL be the integer on the first line of
`files.exit` when that file ends with a newline; without one it is 124 for
a timed-out run and 1 otherwise, as "Process runner" maps a program a
signal ended. `stderr` is `files.stderr`'s text, empty when the file is
missing. The follow SHALL remove the record file before it returns, and a
file it cannot read or remove SHALL fail nothing.

#### Scenario: Follow reads an ended program's files
- **WHEN** a test writes the row's files under a new temporary folder, with a record naming the pid of a `/bin/sh -c 'exit 0'` it has waited for, and calls `follow_process` with no timeout, no stall and a poll of 20 milliseconds
- **THEN** the lines, exit code and stderr are the row's, `timed_out` and `stalled` are false, the record file is gone, and the call returns in under 2 seconds:

| `stdout` file | `exit` file | `stderr` file | Record file | Lines | Exit code | `stderr` |
|---|---|---|---|---|---|---|
| `a\n\nb` | `0\n` | `warn\n` | written | `a`, `b` | 0 | `warn\n` |
| `a\n` | missing | missing | written | `a` | 1 | empty |
| `a\n` | `7` | missing | missing | `a` | 1 | empty |
| missing | `3\n` | missing | written | none | 3 | empty |

#### Scenario: Follow waits for a running program
- **WHEN** a test starts `/bin/sh -c 'sleep 0.5; echo late; printf "0\n" > exit'` in its own process group in a new temporary folder with its stdout going to the `stdout` file, writes its record with its start ticks from `/proc/<pid>/stat`, and calls `follow_process` with `exit` as the exit file, no timeout, no stall, a `kill_grace` of 300 milliseconds and a poll of 20 milliseconds
- **THEN** `on_line` receives `late`, the exit code is 0, the call takes at least 300 milliseconds and under 5 seconds, and the record file is gone

#### Scenario: Follow limits
- **WHEN** a test starts `/bin/sh -c 'i=0; while [ $i -lt 50 ]; do sleep 0.1; i=$((i+1)); done'` in its own process group with its stdout going to the `stdout` file, writes its record with its start ticks, sets the record file's modified time as the row says, and calls `follow_process` with the row's limits, a `kill_grace` of 300 milliseconds and a poll of 20 milliseconds
- **THEN** the outcome is the row's, the call returns in under 3 seconds, and the program has exited within one more second:

| Record file's modified time | Timeout | Stall | Timed out | Stalled | Exit code |
|---|---|---|---|---|---|
| now | 300 ms | none | true | false | 124 |
| 10 seconds ago | 9 seconds | none | true | false | 124 |
| now | none | 300 ms | false | true | 1 |
| now | 5 seconds | 300 ms | false | true | 1 |

#### Scenario: An ended record's group is never signalled
- **WHEN** a test starts the "Follow limits" program in its own process group, writes a record whose `pid` is that of a `/bin/sh -c 'exit 0'` it has waited for, with no start ticks, and whose `pgid` is the running program's pid, and calls `follow_process` with a timeout of 100 milliseconds
- **THEN** the call returns in under 2 seconds with `timed_out` false, and the program is still running; the test then stops it

### Requirement: Detached process
`run_process_detached(spec: &ProcessSpec, files: &ProcessFiles, watch:
&ProcessWatch, poll: Duration, on_line: &mut dyn FnMut(&str)) ->
Result<ProcessOutcome, ProcessError>` in `osq-kernel-harnesses` SHALL run
one program whose output goes to files instead of pipes, so the program
keeps running when its caller dies.

It SHALL first find the program: `spec.program` as it is, relative to
`spec.cwd`, when it holds a `/`, and otherwise the first `<folder>/<program>`
over the folders of `PATH` in `spec.env`. A program that is not a file with
an execute bit, or a missing `PATH`, gives `ProcessError::Spawn` with the
program and the message `program not found`, and starts nothing.

It SHALL then create the files' folders, create or empty `files.stdout` and
`files.stderr`, remove an old `files.exit`, and start `/bin/sh -c '"$@";
printf "%s\n" "$?" > "$0"'` with `files.exit`, the found program and
`spec.args` as its arguments: in `spec.cwd`, with only `spec.env`, with no
stdin, with stdout and stderr going to those two files, and as the leader
of a new process group as "Process groups" says. The shell writes the
program's exit code to `files.exit` when the program ends. A shell that
cannot be started gives `ProcessError::Spawn`.

When `watch.record` is set it SHALL write the shell's record there as
"Process records" says. It SHALL then follow the program exactly as
"Process follow" says, with `spec.timeout` counted from the start,
`watch.stall`, `spec.kill_grace` and `poll`, give the same outcome, reap
its child, and remove the record.

#### Scenario: Detached output goes to files
- **WHEN** `run_process_detached` runs `/bin/sh` with the arguments `-c` and `echo one; echo; echo two; echo err >&2; exit 3` in a new temporary folder, with files at the stem `out/1` under it, a record path under it, no timeout, no stall and a poll of 20 milliseconds
- **THEN** `on_line` receives `one` and `two`, the outcome has exit code 3, `timed_out` false, `stalled` false and `stderr` `err\n`, `out/1.jsonl` holds `one\n\ntwo\n`, `out/1.exit` holds `3\n`, and the record file is gone

#### Scenario: Detached limits
- **WHEN** `run_process_detached` runs `/bin/sh -c 'i=0; while [ $i -lt 50 ]; do sleep 0.1; i=$((i+1)); done'` with the row's timeout and stall, a `kill_grace` of 300 milliseconds and a poll of 20 milliseconds
- **THEN** the outcome is the row's, the run returns in under 3 seconds, and the exit file does not exist:

| Timeout | Stall | Timed out | Stalled | Exit code |
|---|---|---|---|---|
| 300 ms | none | true | false | 124 |
| none | 300 ms | false | true | 1 |

#### Scenario: Detached record while running
- **WHEN** `run_process_detached` runs `/bin/sh -c 'echo started; i=0; while [ $i -lt 10 ]; do sleep 0.1; i=$((i+1)); done'` with a record path, and `on_line` reads the record when `started` arrives
- **THEN** `read_process_record` gives a record whose `pid` and `pgid` are equal and whose `start_ticks` is some, `process_record_alive` with `/proc` is true for it, and after the run returns the record file is gone

#### Scenario: Detached program not found
- **WHEN** `run_process_detached` runs each row's program with the row's `PATH` in `spec.env`
- **THEN** it gives `ProcessError::Spawn` with that program and the message `program not found`, and the stdout file does not exist:

| Program | `PATH` |
|---|---|
| `no-such-osq-program` | `/usr/bin:/bin` |
| `sh` | not set |
| `./missing.sh` | `/usr/bin:/bin` |

#### Scenario: Detached program found on the path
- **WHEN** `run_process_detached` runs the program `sh` with the arguments `-c` and `echo found`, with `PATH` `/usr/bin:/bin` in `spec.env`
- **THEN** `on_line` receives `found` and the exit code is 0

### Requirement: Recorded verify
`run_verify_recorded(request: &VerifyRequest, record: &Path) ->
Result<VerifyOutcome, ProcessError>` in `osq-kernel-harnesses` SHALL behave
as `run_verify` and also write the shell's process record at `record` right
after the shell starts, as "Process records" writes one, and remove it when
the run ends, so the loop can stop a verify whose osq died (rust-loop
"Stray groups"). `run_verify` SHALL keep writing no record.

#### Scenario: Verify record while running
- **WHEN** `run_verify_recorded` runs the command `sleep 0.3; cat "$RECORD"` with `RECORD` in `extra_env` set to the record path, under a new temporary folder
- **THEN** the outcome has exit code 0 and its output is one JSON object whose `pid` and `pgid` are equal and whose `startTicks` is a number, and after the run returns the record file is gone

#### Scenario: Verify without a record
- **WHEN** `run_verify` runs `echo ok` in a new temporary folder
- **THEN** the outcome's output is `ok\n` and the folder holds no file

### Requirement: Pi output files
`PiHarness::start` SHALL act on the request's `output` and `adopt`, as
rust-runners "Output and adoption settings" gives them. Without `output` it
runs pi through pipes as before.

- With `output` and `adopt` false, it SHALL run pi through
  `run_process_detached` with `ProcessFiles::at(output)`, the request's
  `stall` and `record`, and the harness's output poll.
- With `output` and `adopt` true, it SHALL start no program and follow the
  recorded one through `follow_process` with those files, the request's
  `record`, and `FollowLimits` of the request's `timeout` and `stall`, the
  harness's kill grace and its output poll. A request with `adopt` true and
  no `output` or no `record` SHALL give a `StartError` with the message
  `cannot adopt without output files and a process record`.

Either way every line is translated, a settled pi's group is stopped, and
the exit, the stalled error and the failure text are built exactly as for a
piped start. With `adopt` true a settled pi's group is signalled only while
`process_record_alive` holds for its record, so an ended program's group id
is never signalled. The output poll SHALL be `config.timeouts.output_poll` for
`PiHarness::from_config` and `Timeouts::default().output_poll` for
`PiHarness::new`.

#### Scenario: Pi writes to files
- **WHEN** a pi harness runs the committed fake pi's row mode twice in fresh temporary folders, once without `output` and once with `output` set to `out/1` under the folder
- **THEN** both starts give the same events and the same `HarnessExit`, and after the second `out/1.jsonl` holds every line the fake pi wrote to stdout:

| Mode |
|---|
| `settle` |
| `settled-with-stderr` |
| `missing-key` |
| `fail` |

#### Scenario: Adopted pi reads the files
- **WHEN** a test copies `tests/fixtures/pi/pi-run.jsonl` to `out/1.jsonl` in a new temporary folder, writes `0\n` to `out/1.exit` and a record naming a pid that has exited, and a pi harness whose program is `no-such-osq-program` starts a request with `output` `out/1`, that record and `adopt` true
- **THEN** the start gives the events `pi_line_events` gives for those lines in order and an exit with code 0, and the record file is gone

#### Scenario: Adoption needs files and a record
- **WHEN** a pi harness starts a request with `adopt` true and the row's fields
- **THEN** it gives a `StartError` with the message `cannot adopt without output files and a process record`:

| `output` | `record` |
|---|---|
| none | some |
| some | none |
