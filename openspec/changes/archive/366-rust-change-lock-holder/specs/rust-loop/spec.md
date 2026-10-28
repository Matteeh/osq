## ADDED Requirements

### Requirement: Change lock
`take_change_lock(change: &Path, name: &str, holder: &LockHolder, when_busy: WhenBusy) -> Result<LockOutcome, ChangeLockError>`
in `osq-kernel-loop` SHALL be the one lock every writer of a change takes,
as ADR 031 section 3 decides. It opens `<change>/.run/delivery.lock`,
creating `.run/` and the file when missing, never truncating it on open and
never deleting it, and takes an exclusive lock on it with std
`File::try_lock`. `name` is the change folder's name, used in texts.

- When the lock is free, it SHALL replace the file's text with the
  holder record of `holder` and return `LockOutcome::Held(ChangeLock)`.
  The lock is held until the `ChangeLock` is dropped. A record left in the
  file by a process that no longer holds the lock never blocks: the lock
  is the truth, and the record is read only while another handle holds the
  lock.
- With `WhenBusy::Skip`, a lock another handle holds SHALL return
  `LockOutcome::Skipped` at once, whatever the record says. The loop and
  reaction delivery use it.
- With `WhenBusy::Wait { wait, retry }`, a lock another handle holds SHALL
  be decided by its record. A `task` or `verify` holder SHALL return
  `ChangeLockError::Busy` at once. A `command` holder, or a record that is
  empty or cannot be read, SHALL be tried again every `retry` until the lock
  is free or `wait` has passed since the first try; a free lock is taken as
  above, and a lock still held after `wait` SHALL return
  `ChangeLockError::Busy` with the record read on the last try.
  `WhenBusy::Wait` never returns `Skipped`.
- `WhenBusy::for_command(timeouts: &Timeouts)` SHALL give
  `WhenBusy::Wait` with `wait` rust-config's `timeouts.change_lock_wait` and
  `retry` its `timeouts.change_lock_retry`.
- Any IO error opening, locking, reading or writing the file SHALL return
  `ChangeLockError::Io { change, message }` with `name` and the error's
  display text.

`LockHolder`, `HolderKind`, `WhenBusy`, `LockOutcome`, `ChangeLock`,
`ChangeLockError` and `take_change_lock` SHALL be exported from the crate
root.

#### Scenario: Free lock
- **WHEN** `take_change_lock` runs on a change folder with no `.run/` folder, with `WhenBusy::Skip` and then, after the first lock is dropped, with `WhenBusy::Wait`, each with the holder `task`, pid 4242, since 1000
- **THEN** each returns `Held`, and while each is held `.run/delivery.lock` holds `{"kind":"task","pid":4242,"since":1000}` followed by a newline

#### Scenario: Holder kinds
- **WHEN** a test holds the lock of change `001-a` through its own handle, with the file holding the record of the row's holder, and `take_change_lock` runs with the holder `command`, pid 7, since 1200 and the row's mode, where `Wait` has `wait` 2 s and `retry` 50 ms
- **THEN** it returns the row's result within the row's time

| Holder record | Mode | Result | Time |
|---|---|---|---|
| `task`, pid 4242, since 475 | `Skip` | `Skipped` | under 1 s |
| `task`, pid 4242, since 475 | `Wait` | `Busy` with that holder and the age 725 s | under 1 s |
| `verify`, pid 4243, since 1170 | `Wait` | `Busy` with that holder and the age 30 s | under 1 s |
| `command`, pid 4244, since 1195 | `Wait` | `Busy` with that holder and the age 5 s | 2 s or more |
| an empty file | `Wait` | `Busy` with no holder and no age | 2 s or more |

#### Scenario: Wait ends when the lock is freed
- **WHEN** a test holds the lock of `001-a` with the record `command`, pid 4244, since 1195, drops its handle after 200 ms from another thread, and `take_change_lock` runs with `WhenBusy::Wait` with `wait` 5 s and `retry` 50 ms
- **THEN** it returns `Held` in under 5 s, and the file then holds the new holder's record

#### Scenario: Stale record without a lock
- **WHEN** `.run/delivery.lock` holds the record `task`, pid 4242, since 475 and no handle holds the lock, and `take_change_lock` runs with `WhenBusy::Wait` with `wait` 5 s and the holder `command`, pid 7, since 1200
- **THEN** it returns `Held` in under 1 s, and the file holds `{"kind":"command","pid":7,"since":1200}` followed by a newline

#### Scenario: Change lock IO error
- **WHEN** `.run/delivery.lock` of `001-a` is a folder and `take_change_lock` runs with either mode
- **THEN** it returns `ChangeLockError::Io` with `change` `001-a` and a message that is not empty

#### Scenario: Wait from config
- **WHEN** `WhenBusy::for_command` gets `Timeouts::default()`
- **THEN** it returns `WhenBusy::Wait` with `wait` 30 s and `retry` 100 ms

### Requirement: Change lock holder record
A `LockHolder` SHALL hold `kind: HolderKind`, `pid: u32` and `since: u64`,
the Unix time in whole seconds when the hold began, with public fields and
`LockHolder::new(kind, pid, since)`. `LockHolder::now(kind)` SHALL give the
current process's id and the current Unix time. `HolderKind` is `Task`,
`Verify` or `Command`, written `task`, `verify` and `command`. The record in
the lock file SHALL be one line of JSON with the keys `kind`, `pid` and
`since` in that order, followed by a newline. A record whose JSON is not
valid, whose `kind` is another word, or whose `pid` or `since` is missing or
not a non-negative integer SHALL be read as no holder.

#### Scenario: Holder records
- **WHEN** the lock file holds each text below while another handle holds the lock, and `take_change_lock` runs with `WhenBusy::Wait` with `wait` 100 ms and `retry` 50 ms
- **THEN** the `Busy` error carries the holder in the table

| File text | Holder |
|---|---|
| `{"kind":"verify","pid":12,"since":1100}\n` | `verify`, pid 12, since 1100 |
| `{"kind":"command","pid":13,"since":1150}` | `command`, pid 13, since 1150 |
| `{"kind":"agent","pid":12,"since":1100}\n` | none |
| `{"kind":"task","pid":-1,"since":1100}\n` | none |
| `{"kind":"task","since":1100}\n` | none |
| `not json` | none |

### Requirement: Change lock refusal
`ChangeLockError::Busy` SHALL carry the change name, the holder as an
`Option<LockHolder>`, and the age as an `Option<Duration>`: the asking
holder's `since` minus the holder's `since` in whole seconds, 0 when the
holder's is later, and none when there is no holder. `ChangeLockError`
SHALL implement `std::error::Error`, and its display SHALL be the refusal
text below, with the age written as `<s>s` under a minute,
`<m>m <s>s` under an hour, and `<h>h <m>m` from an hour on:

| Holder | Text |
|---|---|
| `task` | `<change> is busy: a task (pid <pid>) has held its lock for <age>; wait for it to end, or run osq show <change> to follow it` |
| `verify` | `<change> is busy: a verify (pid <pid>) has held its lock for <age>; wait for it to end, or run osq show <change> to follow it` |
| `command` | `<change> is busy: a command (pid <pid>) has held its lock for <age>; try again when it ends` |
| none | `<change> is busy: another process holds its lock; try again in a moment` |

`ChangeLockError::Io` SHALL display as
`change lock of <change> could not be taken: <message>`.

#### Scenario: Refusal texts
- **WHEN** a `ChangeLockError` in the table is displayed
- **THEN** it reads the row's text

| Error | Text |
|---|---|
| `Busy` of `001-a`, `task` pid 4242, age 725 s | `001-a is busy: a task (pid 4242) has held its lock for 12m 5s; wait for it to end, or run osq show 001-a to follow it` |
| `Busy` of `001-a`, `verify` pid 4243, age 30 s | `001-a is busy: a verify (pid 4243) has held its lock for 30s; wait for it to end, or run osq show 001-a to follow it` |
| `Busy` of `001-a`, `command` pid 4244, age 5 s | `001-a is busy: a command (pid 4244) has held its lock for 5s; try again when it ends` |
| `Busy` of `001-a`, `task` pid 1, age 3725 s | `001-a is busy: a task (pid 1) has held its lock for 1h 2m; wait for it to end, or run osq show 001-a to follow it` |
| `Busy` of `001-a`, `task` pid 1, age 0 s | `001-a is busy: a task (pid 1) has held its lock for 0s; wait for it to end, or run osq show 001-a to follow it` |
| `Busy` of `001-a`, no holder | `001-a is busy: another process holds its lock; try again in a moment` |
| `Io` of `001-a`, message `Is a directory (os error 21)` | `change lock of 001-a could not be taken: Is a directory (os error 21)` |

## MODIFIED Requirements

### Requirement: Delivery lock
Delivery to a change SHALL first take the change lock of rust-loop "Change
lock" on the change folder with `WhenBusy::Skip` and the holder
`LockHolder::now(HolderKind::Command)`. It SHALL hold the lock until
delivery to that change ends, and take it once per change. A lock held by
another open handle, `LockOutcome::Skipped`, SHALL deliver nothing to that
change and give no failure and no warning, since the holder delivers. A
`ChangeLockError::Io` SHALL give one failure for the feature `delivery`
whose message is `delivery lock of <change folder> could not be taken:
<error>`, with the error's message, and deliver nothing to that change.

#### Scenario: Held lock
- **WHEN** a test holds an exclusive lock on `001-a`'s `.run/delivery.lock` through its own handle and runs delivery with a feature reacting to `rejected`
- **THEN** it gives no failure and no warning, calls no `react`, and writes no cursor; after the test drops its handle, a second delivery calls `react`

#### Scenario: Lock error
- **WHEN** `001-a`'s `.run/delivery.lock` is a folder and delivery runs with a feature reacting to `rejected`
- **THEN** it gives one failure for the feature `delivery` and the change `001-a` whose message starts with `delivery lock of 001-a could not be taken: `, and calls no `react`
