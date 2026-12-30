## MODIFIED Requirements

### Requirement: Run lock
Once the refusals pass, `run` SHALL create `.run/running/<task>.pid`
holding `{"pid":<process id>,"startedAt":<epoch ms>}` only when the file
does not exist, as TypeScript's `acquireLock` does, and SHALL remove it
when the run ends, unless the run keeps the task.

A run keeps the task when it gives an error after the harness exited while
the task has no `.run/dead/<task>.md` and the change no
`.run/regressed/change.md`: a git command passed its limit, for example. It
then leaves the lock and the task's output files as they are, writes no
marker, and gives the error. The next `run` of the task takes the lock over
and finishes the task from its files, without starting the harness again.
Every other ending removes the lock: a done or dead task, a halted change, and
an error before the harness exited or when it never started. A kept lock still
ages as "Lock reaping" of rust-loop says, so a task whose end never succeeds
dies as `timeout`.

When the file exists, `run` SHALL take the lock over only when the task is
adoptable: the lock reads as that object, its `pid` is this process's own
or `/proc/<pid>` does not exist, and `.run/output/<task>.jsonl` exists in
the change folder. It takes the lock over so that only one of two runs can:
it renames the file to `.run/running/<task>.pid.adopting`, writes its own
lock as a new file, and removes the renamed one. It then adopts the task as
rust-run "Task adoption" says. Every other existing lock, and a rename that
finds no file, SHALL fail as before with `Task <task> of <folder> is
already running`, changing nothing.

#### Scenario: Lock removed after a run
- **WHEN** a test runs each "Run outcomes" row
- **THEN** after every run, `.run/running/1.pid` does not exist

#### Scenario: Locks that are not taken over
- **WHEN** a test writes the row's `.run/running/1.pid` and `.run/output/1.jsonl` and runs task 1
- **THEN** the run fails as `run failed: Task 1 of 001-a is already running`, the lock's bytes are unchanged, and no event file is written:

| Lock | `.run/output/1.jsonl` |
|---|---|
| `{"pid":<the pid of a program the test runs>,"startedAt":<now>}` | an empty file |
| `{"pid":<a pid that has exited>,"startedAt":<now>}` | missing |
| `not json` | an empty file |

#### Scenario: Slow git keeps a finished task
- **WHEN** a test builds the repository "Worktree run finds its tree" builds with `gitSeconds = 3` under `[timeouts]` and `core.fsmonitor` naming a script that sleeps 8 seconds once, when the row's file exists in the worktree, then runs task 1 twice
- **THEN** the first run fails with a message that holds `status`, `.run/running/1.pid` and `.run/output/1.jsonl` stay, and `.run/done/1` exists as the row says; the second run gives `Task 1 of 001-a done\n`; `.run/events/1.jsonl` holds one `started`, one `exited` and one `done` line; the lock and the output file are gone; `.run/regressed` does not exist; and the branch `osq/001-a` gained a commit:

| Slow once this exists | `.run/done/1` after the first run |
|---|---|
| `.run/results/1.md` | no |
| `.run/done/1` | yes |

#### Scenario: Refused commit lets go
- **WHEN** a test runs task 1 as "Verified task commit fails" does
- **THEN** `.run/regressed/change.md` exists, and `.run/running/1.pid` and `.run/output/1.jsonl` do not

### Requirement: Task output files
`run` SHALL start pi with the task request's `output` set to
`.run/output/<task>` in the change folder, so pi's stdout goes to
`.run/output/<task>.jsonl`, its stderr to `.run/output/<task>.stderr` and
its exit code to `.run/output/<task>.exit` (rust-harnesses "Pi output
files"), and pi keeps running when osq stops, as ADR 032 section 3 decides.

Before it starts pi, `run` SHALL create `.run/output/` with a `.gitignore`
holding `*\n` when it has none, as `.run/logs/` has, so git never lists the
folder; remove the task's four output files left by an earlier run; and
write the scope audit's before snapshot to `.run/output/<task>.before.json`
as one JSON object that maps each status path to its status code and its
file hash or `null`. After pi exits, the scope audit SHALL read its before
snapshot back from that file, so a run that started the task and a run that
adopted it audit the same way.

When the run ends without keeping the task (rust-run "Run lock"), it SHALL
remove the task's `.jsonl`, `.stderr`, `.exit` and `.before.json` output files before it
removes the lock, and the reaped lock reaction (rust-run "Reaped lock")
SHALL remove them before it removes a lock. So `.run/output/<task>.jsonl`
exists only while a started task has not ended, which is what makes its
lock adoptable (rust-run "Run lock", rust-loop "Lock reaping").

#### Scenario: Output files while pi runs
- **WHEN** a test runs task 1 with the committed fake pi `output-pi`, which lists `openspec/changes/001-a/.run/output` and whether its own stdout is a regular file into `<root>.output` beside the project, then writes `src/a.txt` and the result
- **THEN** the run is done, `<root>.output` holds `1.before.json\n1.jsonl\n1.stderr\nfile\n`, afterwards `.run/output/` holds only `.gitignore` with `*\n`, and `git status --porcelain` names no path under `.run/output`

#### Scenario: Output files removed after a death
- **WHEN** a test runs the "Run outcomes" rows `crash` and `outside`
- **THEN** each dies as its row says, and afterwards `.run/output/` holds only `.gitignore`

### Requirement: Task adoption
A `run` that took a lock over (rust-run "Run lock") SHALL finish the task
the earlier run started instead of starting it again, as ADR 032 section 3
decides. The refusals SHALL leave out the commit catch-up and the worktree
checks for an adoptable task, since the executor's files are expected in
its worktree, and the done and dead marker refusals, since a task that
ended before its run did is finished as "Ended task recovery" says. For
every other task the adopting run:

1. Checks the approval as "Run approval check" says, and reads the before
   snapshot from `.run/output/<task>.before.json`. A snapshot that does not
   read fails the run as `task <task> of <folder> cannot be adopted:
   .run/output/<task>.before.json does not read`.
2. Does not sync, audit done tasks, run the pre-spawn verify, build a
   prompt or append `started`.
3. When `.run/events/<task>.jsonl` holds an `exited` line after its last
   `started` line, the harness's part is over and it appends nothing for
   it. Otherwise it SHALL call `run_task` as "Executor start" says with
   `adopt` true and the same `output`, `record`, stall and timeout, append
   each harness event and then `exited`, and judge the exit as "Executor
   start" and "Stalled task" say, where the result file counts as written
   during the start when it was written at or after the taken-over lock's
   `startedAt`. A pi that is still running is followed until it ends; a pi
   that ended while no osq watched is judged from its files: by its exit
   code when `.run/output/<task>.exit` holds one, and as exit code 1, so
   `crashed` without a result, when it holds none.
4. Goes on as any run: the scope audit against that snapshot, the verdict
   with both verifies run anew, the done record and, in a worktree, the
   verified task commit.

It SHALL end as any run ends: the output files and the lock are removed,
unless it keeps the task again, as "Run lock" says.

#### Scenario: Adopted task finishes
- **WHEN** a test starts `run` of task 1 in a child process with the committed fake pi `adopt-pi` in its `slow` mode, which appends a line to `<root>.runs` beside the project, prints one pi `message_end` line, waits 1.5 seconds in a counted `sleep` loop and then writes `src/a.txt` and the result; kills the child with `SIGKILL` once `.run/running/1.process.json` exists; and then runs task 1 again in its own process
- **THEN** the second run gives `Task 1 of 001-a done\n`; `.run/events/1.jsonl` holds exactly one `started` line and one `exited` line, with exit code 0, and the event types from `started` to `done` equal those an undisturbed run of the same fake pi gives in another scratch project; `<root>.runs` holds one line; `.run/done/1` exists; `.run/running/` holds no file; and `.run/output/` holds only `.gitignore`

#### Scenario: Ended pi is finished from its files
- **WHEN** a test starts and kills the first run as "Adopted task finishes" does, then does what the row says, and then runs task 1 again
- **THEN** the second run ends as the row says, and afterwards `.run/running/` holds no file and `.run/output/` holds only `.gitignore`:

| After the first run is killed | Second run |
|---|---|
| the test waits until `.run/output/1.exit` holds `0\n` | `Task 1 of 001-a done\n`, with one `started` line and one `exited` line with exit code 0 |
| the test kills the process group the record names with `SIGKILL` and waits until it is gone | `run failed: task 1 of 001-a died: crashed`, `.run/dead/1.md` is `---\nreason: crashed\n---\nTask execution ended abnormally (exit code 1).\n`, with one `started` line and one `exited` line with exit code 1 |

#### Scenario: Run killed during verify is adopted
- **WHEN** a test starts `run` of task 1 in a child process with `adopt-pi` in its `quick` mode, which writes at once, on a change whose task verify is `sleep 2 && test -f src/a.txt` with `verify_starts: red`; kills the child with `SIGKILL` once `.run/events/1.jsonl` holds an `exited` line and `.run/running/1.verify.process.json` exists; and then runs task 1 again
- **THEN** the second run gives `Task 1 of 001-a done\n`, `<root>.runs` holds one line, `.run/events/1.jsonl` holds exactly one `started` line and one `exited` line, and `.run/done/1` exists

#### Scenario: Adopted task in a worktree commits
- **WHEN** a test does what "Adopted task finishes" does for a change in its osq worktree
- **THEN** the second run gives `Task 1 of 001-a done\n`, the branch `osq/001-a` gains one commit that holds `src/a.txt`, and the change has no `.run/regressed/` marker

#### Scenario: Adoption without a snapshot fails
- **WHEN** a test writes `.run/running/1.pid` holding a pid that has exited started now and an empty `.run/output/1.jsonl`, with no `.run/output/1.before.json`, and runs task 1
- **THEN** the run fails as `run failed: task 1 of 001-a cannot be adopted: .run/output/1.before.json does not read`, writes no dead marker, and afterwards `.run/running/` holds no file and `.run/output/1.jsonl` does not exist

### Requirement: Run scope audit
`run` SHALL read git status before and after the start, with a `GitVcs` that
has the config's `timeouts`, hash each listed
file, and audit, with core's `audit_scope`, each path whose code or hash
changed. The test folders are `tests` and `benches` beside the nearest
`Cargo.toml` of each path, and the lock rules are Rust's and TypeScript's.
An outside path gives a `scope_violation` event and death; otherwise a
frozen test kills the task as `undeclared_test_change`.

#### Scenario: Scope outcomes
- **WHEN** a test runs the "Run outcomes" rows `outside` and `frozen`
- **THEN** `outside` dies as `scope_violation`, with a `scope_violation` event whose files are `other.txt` and a dead marker whose body is `other.txt`, and `frozen` dies as `undeclared_test_change`, with a dead marker listing `- src/tests/old.rs`
