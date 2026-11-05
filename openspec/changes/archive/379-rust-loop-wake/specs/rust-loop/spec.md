## ADDED Requirements

### Requirement: Pass wake inputs
`PassReport` SHALL also hold what the caller needs to wait, read during the
pass: `poll`, the rust-config `watch.poll` of the config the pass read;
`deadline_ms: Option<i64>`, the earliest deadline the pass knows in epoch
milliseconds, today the `until` of the holds' `pause` read with rust-storage
`timestamp_ms`, and none when no pause holds; and `runs: Vec<PathBuf>`,
the `.run` folder of each change whose state is `Running` or whose lane
started in this pass, in listing order.

#### Scenario: Wake inputs of a pass
- **WHEN** a test runs a pass at `2026-11-04T10:00:00.000Z` on each row's root, with `osq.toml` holding `[watch]\npollSeconds = 7`
- **THEN** the report's `poll` is 7 seconds and its `deadline_ms` and `runs` are the row's:

| Root | Deadline | Runs |
|---|---|---|
| approved `001-a` with one task, ready | none | `001-a/.run` |
| approved `001-a`, and `002-b/.run/paused.md` until `2026-11-04T11:00:00.000Z` | `2026-11-04T11:00:00.000Z` in epoch milliseconds | none |
| approved `001-a` with `.run/done/1` of two tasks | none | `001-a/.run` |

### Requirement: Wake timing
`wake_after(now_ms: i64, poll: Duration, deadline_ms: Option<i64>) ->
Duration` in `osq-kernel-loop` SHALL be pure and give how long the loop
sleeps before its next pass, as ADR 032 section 4 decides: the shorter of
`poll` and the time from `now_ms` to `deadline_ms`, and zero for a deadline
at or before `now_ms`.

#### Scenario: Sleep length
- **WHEN** `wake_after` runs with each row's values, with `poll` 30 seconds
- **THEN** it gives the row's duration:

| Now | Deadline | Duration |
|---|---|---|
| 1000 | none | 30 s |
| 1000 | 6000 | 5 s |
| 1000 | 1000 | 0 |
| 1000 | 500 | 0 |
| 1000 | 1000 + 60000 | 30 s |

### Requirement: Wake source
`Wake` in `osq-kernel-loop` SHALL be the only way the loop learns that
something changed between passes, and a wake signal SHALL carry no data.
`Wake::new() -> Wake` SHALL watch no file, and `Wake::watching(root:
&Path) -> Result<Wake, WakeError>` SHALL also watch `<root>/openspec/`
recursively through the `notify` crate's recommended watcher.
`Wake::sender(&self) -> WakeSender` SHALL give a cloneable handle whose
`wake(&self)` sends one signal, which is how tests fake an event source.

`Wake::watch_runs(&mut self, runs: &[PathBuf]) -> Result<(), WakeError>`
SHALL make the watched `.run` folders exactly the given ones that exist and
lie outside `<root>/openspec/`, which the root watch already covers: it
watches each new one recursively and stops watching each one no longer
given, so the watched set follows changes as they start and finish. A
folder that does not exist yet is left out until a later call finds it.
`Wake::watched(&self) -> Vec<PathBuf>` SHALL give `<root>/openspec` when
watched, then the watched `.run` folders, sorted. On a `Wake::new`, which
has no watcher, `watch_runs` records nothing and `watched` is empty.

A file event SHALL send a signal only when its kind is a create, a modify or
a remove, and not every path it names is the loop's own bookkeeping: a file
named `delivery.lock`, or a path under a `.run/delivered/` folder, since
each pass writes those itself. A watch that cannot be added SHALL be a
`WakeError` with the folder's `path` and the `notify` error's text as
`message`.

`Wake::wait(&mut self, timeout: Duration) -> Woke` SHALL block until a
signal arrives or `timeout` passes, giving `Woke::Signal` or
`Woke::Timeout`, and then drop every other signal already waiting, so the
signals sent during a pass give exactly one more pass. A zero `timeout`
SHALL give `Signal` when one waits and `Timeout` otherwise, without
blocking.

#### Scenario: Faked signals coalesce
- **WHEN** a test sends the row's number of signals through a `Wake::new()`'s sender, then calls `wait` with 50 milliseconds twice
- **THEN** the two waits give the row's results:

| Signals | First wait | Second wait |
|---|---|---|
| 0 | `Timeout` | `Timeout` |
| 1 | `Signal` | `Timeout` |
| 3 | `Signal` | `Timeout` |

#### Scenario: A file write wakes the loop
- **WHEN** a test builds `Wake::watching` on a root with an `openspec/changes/001-a/` folder, writes the row's file, then calls `wait` with 10 seconds
- **THEN** the wait gives the row's result, and a `Signal` comes in under 5 seconds:

| File | Result |
|---|---|
| `openspec/changes/001-a/tasks/1.md` | `Signal` |
| `openspec/changes/001-a/.run/delivery.lock` | `Timeout` after a wait of 300 milliseconds instead of 10 seconds |
| `openspec/changes/001-a/.run/delivered/run` | `Timeout` after a wait of 300 milliseconds instead of 10 seconds |

#### Scenario: Watched run folders follow the changes
- **WHEN** a test builds `Wake::watching` on a root, makes `.run` folders `a/.run` and `b/.run` in a second scratch folder outside the root, then calls `watch_runs` with the row's folders
- **THEN** `watched` gives `<root>/openspec` and then the row's folders, and a file written into a watched folder gives `Signal` on a `wait` of 10 seconds:

| Calls | Watched after the last call |
|---|---|
| `[a/.run, b/.run]` | `a/.run`, `b/.run` |
| `[a/.run, b/.run]`, then `[b/.run]` | `b/.run` |
| `[a/.run, c/.run]`, where `c/.run` does not exist | `a/.run` |
| `[<root>/openspec/changes/001-a/.run]` | none |

### Requirement: Loop run
`Loop::run(&mut self, wake: &mut Wake, clock: &dyn Clock, until: &mut dyn
FnMut(&PassReport) -> bool) -> Result<(), PassError>` in `osq-kernel-loop`
SHALL repeat ADR 031 section 2's five steps: run a pass at the clock's
`now_ms`, hand the report's `runs` to `wake.watch_runs`, return when
`until` gives true for the report, and otherwise `wake.wait` for
`wake_after` of the clock's `now_ms`, the report's `poll` and its
`deadline_ms`, then run the next pass. A pass error SHALL be returned as
it is, and a `WakeError` as `PassError::Io` with its `path` and `message`.
`Clock` SHALL be a trait with `now_ms(&self) -> i64`, and `SystemClock`
its implementation reading the system time, so tests drive the wait with a
fake clock.

#### Scenario: Run until
- **WHEN** a test runs `Loop::run` with a `Wake::new()`, a fake clock fixed at `2026-11-04T10:00:00.000Z` and an `until` that does the row's action and stops on the row's call, on a root with no change and `osq.toml` holding `[watch]\npollSeconds = 30`
- **THEN** `until` is called the row's number of times, and `run` returns `Ok` well before the poll:

| Until | Calls |
|---|---|
| stops on its first call | 1 |
| sends three signals through the wake's sender on its first call and stops on its second | 2 |
| sends one signal on each of its first two calls and stops on its third | 3 |

#### Scenario: Run sleeps to the deadline
- **WHEN** a test runs `Loop::run` with a `Wake::new()`, a fake clock fixed at `2026-11-04T10:00:00.000Z` and an `until` that stops on its second call, on a root whose approved `002-b` has a `.run/paused.md` until `2026-11-04T10:00:00.200Z` and whose `osq.toml` holds `[watch]\npollSeconds = 30`
- **THEN** `run` returns `Ok` after about 200 milliseconds, under 5 seconds

### Requirement: Notify in the loop only
The workspace's `notify` dependency SHALL be declared once in the root
`Cargo.toml`'s `[workspace.dependencies]`, and `osq-kernel-loop` SHALL be
the only crate that depends on it, as ADR 032 section 4 decides.

#### Scenario: Only the loop depends on notify
- **WHEN** the rust-linter corpus test lists the workspace members that depend directly on `notify`
- **THEN** it gives `osq-kernel-loop` alone
