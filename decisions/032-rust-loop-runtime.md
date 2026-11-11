---
status: accepted
applies_to: [group:rust]
rule: Rust core, kernels, features and loop are synchronous, one thread per running change; async stays at the server edge; file events plus a poll wake the loop.
checks:
  - tests/rust-adrs.test.ts
  - crates/kernel/linter/tests/async_runtime_corpus.rs
  - crates/kernel/loop/tests/pass_lanes.rs
  - crates/kernel/loop/tests/loop_wake.rs
  - crates/kernel/loop/tests/loop_wake_files.rs
  - crates/kernel/linter/tests/notify_users_corpus.rs
  - crates/kernel/harnesses/tests/process_groups.rs
  - crates/kernel/harnesses/tests/process_stall.rs
  - crates/kernel/harnesses/tests/process_records.rs
  - crates/features/run/tests/run_stall.rs
  - crates/kernel/harnesses/tests/process_stop.rs
  - crates/kernel/loop/tests/reap_locks.rs
  - crates/kernel/loop/tests/reap_strays.rs
  - crates/kernel/loop/tests/pass_reap.rs
  - crates/features/run/tests/run_reaped.rs
  - crates/kernel/harnesses/tests/process_detached.rs
  - crates/kernel/harnesses/tests/process_follow.rs
  - crates/kernel/loop/tests/reap_adoption.rs
  - crates/kernel/loop/tests/pass_adoption.rs
  - crates/features/run/tests/run_adoption.rs
  - crates/features/watch/tests/watch_loop.rs
  - crates/features/watch/tests/watch_supervisor.rs
  - crates/features/watch/tests/watch_service.rs
---
# 032. Rust loop runtime

Date: 2026-10-27

Amended 2026-11-10 (change 382): section 3 follows an adopted task by a poll instead of a pidfd and runs its verify again instead of adopting it; section 5 leaves an adoptable lock alone.

Amended 2026-11-11 (change 383): section 6 says how the service is stopped.

## Status

Accepted by Mathias on 2026-10-27 on approving change 365,
rust-loop-runtime-adr, after the design session recorded on the Notion page
"Loop design brief (2026-10-24)", sections "Runtime" and Q6. ADR 031 decides
what one loop pass does; this ADR decides how the loop runs. For group
`rust` it replaces parts of ADR 012 (section 6); ADR 012 still governs the
TypeScript watch service.

Scope: this ADR governs every capability in group `rust`, the Rust crates, not
the TypeScript code under `src/`.

## Context

The TypeScript watcher wakes on chokidar events and on a one-second
`setInterval`, runs inside a Node worker that ADR 012's watch service
supervises, and keeps its tasks as children of that worker. It has no rule
on threads, because Node has one.

The Rust loop needs that rule before its first line. Running changes in
parallel (ADR 027) means several lanes at once; the server (ADR 014) needs
to call the same command functions from an HTTP stack, and the common Rust
HTTP stacks are async. Without a decision, an async runtime would spread
from the server's edge into every kernel, and each crate would pick its own
way to wait for files, processes and timers.

Two facts shape the answer. Every slow thing the loop waits on is a child
process, a file or a timer, and the number of running changes is small, set
by config and by the machine. And the filesystem is the protocol: state is
marker files and append-only `.jsonl` events, so a wake signal never needs
to carry data.

## Decision

### 1. Synchronous code, one thread per running change

- `osq-core`, every kernel crate, every feature crate and the loop are
  synchronous. No function in them is `async`, and none depends on an async
  runtime such as `tokio`, `async-std` or `smol`.
- The loop runs on one thread. Each running change gets one lane: one OS
  thread that runs that change's feature commands through `run_command`, one
  at a time. ADR 027's rule decides how many changes run, so it also bounds
  the lane threads.
- Threads share no state that matters. A lane reports back to the loop over
  a channel that says only "this lane finished" or "this lane failed"; what
  happened is in the change's files, and the next pass reads them.
- A task, a verify and every other child process run in their own process
  group, so one kill reaches the whole tree.

### 2. Async only at the server's edge

The server app may use an async runtime for HTTP. It calls the same command
functions as the CLI, each through `spawn_blocking` or an equivalent thread
hand-off, and it never adds an `async` function to a crate below it.

Revisit this with a new ADR only on evidence: when one machine needs more
running changes than OS threads serve well, or when a kernel must wait on
many sockets at once, measured on osq's own runs.

### 3. Supervision tree

The watch service supervises the loop, the loop supervises lanes, and a lane
supervises the processes it starts.

- A task outlives a loop restart. Every process the loop starts is
  recorded with its pid and start time in the change's markers, and a
  task's harness writes its output and exit code to files. After a restart,
  the loop adopts each started task whose osq is gone: the run feature
  follows its process by reading the record and the files on a poll from
  config, and finishes the task from the files, as it does for its own
  child. A verify is not adopted: its record lets the loop stop the old
  verify group, and the adopting run starts verify again.
- Stall detection: a task whose output and events have not grown for a time
  from config is killed as stalled.
- Hard caps: every task, verify and agent run has a time limit from config
  (ADR 029). A kill sends `TERM` to the process group, then `KILL` after a
  grace from config.
- A lane thread that panics fails only its change: the loop records the
  failure, and the next pass treats the change as it would after a crash.
  A loop that panics exits non-zero, and the watch service restarts it.
- cgroups and containers are optional. A project may run tasks inside them,
  but nothing in the loop needs them.

### 4. Waking: file events, a poll and exact timers

- The loop sleeps between passes. The `notify` crate wakes it on changes
  under `openspec/` and under each running change's worktree `.run/`.
  `notify` is a new workspace dependency, and only the loop kernel uses it.
- A poll catches what file events miss, such as main moving or a file
  system that drops events. Its interval comes from config, 30 seconds by
  default.
- Timers wake exactly. The loop sleeps until the earlier of the poll and the
  next deadline it knows, such as a pause's end, a retry's backoff or a
  hard cap, and runs a pass then.
- A wake signal carries no data. The domain events in `.jsonl` files stay
  the only truth; a pass reads them whatever woke it, and wake signals that
  arrive during a pass coalesce into one more pass.
- An empty pass is cheap: one ref read per change and one size check per
  event file.

### 5. What the loop reaps

Reaping is housekeeping, step 1 of ADR 031's pass. The loop reaps only what
its records name:

- A running lock whose recorded process is gone, unless its task was
  started and can be adopted (section 3), or one older than the stale limit
  from config.
- No change lock (ADR 031 section 3): it is an OS file lock the system
  releases when its holder dies, and the next holder rewrites its record.
- Stray processes: a process group recorded for a task or verify that is
  done, dead or gone from the queue. The loop kills the group and appends
  an event that names it.

The loop appends `lock_reaped` and leaves the lock; the run feature reacts by
recording the task dead and removing the lock.

The loop never kills a process it has no record of. Anything else that looks
stray is reported, as doctor's stray-processes check does today, and left
to a human.

### 6. The Rust watch service and ADR 012

These parts of ADR 012 carry over unchanged:

- One supervisor per project, started and stopped by `osq watch
  --background` and `osq watch --stop`, and one loop per project.
- Records under `~/.osq/watch/<hash>/`, counted only while their pid is
  alive, and a log capped by size from config.
- Restart backoff from config, doubling to a maximum, and an immediate
  restart on exit 75 for a new build.
- The loop acts on a new build between passes only.
- The service never builds osq and never runs git. No systemd or launchd
  units.

These parts are replaced:

- The Node worker becomes the Rust loop process, and chokidar with a
  one-second interval becomes `notify` with the poll of section 4.
- The new-build check reads the installed `osq` binary instead of the
  `dist/` build's file times, so the build-settle wait goes away.
- Stopping the loop never stops a task: the service stops the loop, and the
  next loop adopts what is still running (section 3).
- `osq watch --stop` removes the supervisor's record, and the supervisor,
  which checks it, stops its loop and ends; a signal to the supervisor's
  process group follows only when it has not ended in the stop wait from
  config. Rust osq handles no signal itself.

The config keys keep ADR 012's names where the meaning is the same; each
item that ports one adds it to the config kernel.

## Enforcement

- `tests/rust-adrs.test.ts` proves ADR 032 is accepted for group `rust`,
  names its checks, and is linked from the index once.
- `crates/kernel/linter/tests/async_runtime_corpus.rs` proves that no core, kernel or feature crate reaches `tokio`, `async-std` or `smol` through `Cargo.lock`.
- `crates/kernel/loop/tests/pass_lanes.rs` proves each running change runs on its own lane thread that reports only finished or failed, and that a panic fails only its lane.
- `crates/kernel/loop/tests/loop_wake.rs` proves the loop sleeps until a signal, the poll or the pass's next deadline, and runs one more pass for the signals of a pass.
- `crates/kernel/loop/tests/loop_wake_files.rs` proves a file write under `openspec/` or a watched `.run/` wakes the loop and the loop's own lock and cursor writes do not.
- `crates/kernel/linter/tests/notify_users_corpus.rs` proves only the loop kernel depends on `notify`.
- `crates/kernel/harnesses/tests/process_groups.rs` proves every program runs in its own process group and dies with it.
- `crates/kernel/harnesses/tests/process_stall.rs` proves a program that writes nothing for the stall time is stopped by group with `TERM`, then `KILL` after the grace.
- `crates/kernel/harnesses/tests/process_records.rs` proves each run is recorded with its pid, group and start ticks and that a reused pid counts as gone.
- `crates/features/run/tests/run_stall.rs` proves a stalled task dies as `timeout` with a marker naming the stall.
- `crates/kernel/harnesses/tests/process_stop.rs` proves a recorded group is stopped with `TERM`, then `KILL` after the grace, and a gone record is not signalled.
- `crates/kernel/loop/tests/reap_locks.rs` proves a running lock whose holder is gone or stale is reaped once.
- `crates/kernel/loop/tests/reap_strays.rs` proves a recorded group whose task has no live lock is stopped and an unrecorded process survives.
- `crates/kernel/loop/tests/pass_reap.rs` proves each pass reaps in housekeeping and never restarts a task that holds a running lock.
- `crates/features/run/tests/run_reaped.rs` proves the run feature records a reaped task dead and removes its lock.
- `crates/kernel/harnesses/tests/process_detached.rs` proves a program's output and exit code go to files and its record lasts while it runs.
- `crates/kernel/harnesses/tests/process_follow.rs` proves a recorded program is followed from its files to its exit code, with the timeout and the stall.
- `crates/kernel/loop/tests/reap_adoption.rs` proves a lock whose holder is gone and whose task output exists is left for adoption and an old verify group is stopped.
- `crates/kernel/loop/tests/pass_adoption.rs` proves a pass starts a lane for an adoptable task.
- `crates/features/run/tests/run_adoption.rs` proves a second run finishes a task whose first osq was killed.
- `crates/features/watch/tests/watch_loop.rs` proves the loop stops with code 75 between passes when its program file changed and removes its record.
- `crates/features/watch/tests/watch_supervisor.rs` proves the supervisor restarts the loop at once on exit 75 and with a doubling wait after a crash, and ends when its record is gone.
- `crates/features/watch/tests/watch_service.rs` proves the service starts detached and that stopping it ends the supervisor and leaves a task's process alive.

## Consequences

- Every crate below the server stays plain functions that tests call
  directly; no test needs a runtime.
- Each running change costs one OS thread, which caps how many changes one
  machine runs before this ADR is revisited.
- Restarting the loop for a new build or a crash costs no task's work.
- The loop depends on recorded pids, so every process it starts must be
  recorded before it can be adopted or reaped.
- A missed file event delays a pass by up to the poll interval, never
  longer.

## Rejected

- **Async everywhere.** It colours every function, brings a runtime into
  every crate and every test, and buys nothing for a few processes and
  files.
- **A thread per task instead of per change.** A change runs one task at a
  time (ADR 027), so a lane per change is enough.
- **Polling only.** A short poll wastes passes; a long one makes every step
  slow.
- **File events only.** Events get lost on some file systems, and main
  moving and timers raise none.
- **Killing tasks when the loop stops.** A new build or a crash would throw
  away running work.
- **Supervision by systemd, launchd or containers.** It ties osq to one
  platform; ADR 012 rejected the units for the same reason.
