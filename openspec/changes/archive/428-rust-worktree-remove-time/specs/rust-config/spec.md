## MODIFIED Requirements

### Requirement: Timeouts and concurrency
`maxConcurrency` SHALL be an integer read into `Config.max_concurrency: u64`,
default 1. `timeouts` SHALL be a table read into `Config.timeouts`, a
`Timeouts` struct of `std::time::Duration` fields deriving `Debug`, `Clone`,
`Copy`, `PartialEq` and `Eq`. Its keys, in reading order, are integers:

| Key | Field | Unit | Default |
|---|---|---|---|
| `staleLockSeconds` | `stale_lock` | seconds | 2700 |
| `taskTimeoutSeconds` | `task_timeout` | seconds | 1800 |
| `verifyTimeoutSeconds` | `verify_timeout` | seconds | 600 |
| `harnessPreflightSeconds` | `harness_preflight` | seconds | 10 |
| `harnessKillGracePeriodMs` | `harness_kill_grace` | milliseconds | 5000 |
| `gitSeconds` | `git` | seconds | 10 |
| `gitCommitSeconds` | `git_commit` | seconds | 120 |
| `gitRemoteSeconds` | `git_remote` | seconds | 120 |
| `gitWorktreeRemoveSeconds` | `git_worktree_remove` | seconds | 1800 |
| `changeLockWaitSeconds` | `change_lock_wait` | seconds | 30 |
| `changeLockRetryMs` | `change_lock_retry` | milliseconds | 100 |
| `taskStallSeconds` | `task_stall` | seconds | 900 |
| `outputPollMs` | `output_poll` | milliseconds | 200 |

The defaults are TypeScript's `DEFAULT_CONFIG.timeouts`, `DEFAULT_GIT_SECONDS`,
`DEFAULT_GIT_COMMIT_SECONDS`, `DEFAULT_GIT_REMOTE_SECONDS` and
`DEFAULT_GIT_WORKTREE_REMOVE_SECONDS`, and
`DEFAULT_CONFIG.maxConcurrency`. The two change lock keys have no
TypeScript counterpart: `change_lock_wait` is how long a command waits for
a change lock another command holds, as ADR 031 section 3 decides, and
`change_lock_retry` is how often it tries the lock again while it waits.
`task_stall` has no TypeScript counterpart either: it is how long a task's
harness may write no output before osq stops it as stalled, as ADR 032
section 3 decides. `output_poll` has none either: it is how often osq reads
a running task's output files and checks its recorded process, as ADR 032
section 3 decides.

#### Scenario: Timeout defaults
- **WHEN** `parse_config` reads each text below
- **THEN** `max_concurrency` is 1 and `timeouts` holds every default of the table above, with `stale_lock` `Duration::from_secs(2700)` and `harness_kill_grace` `Duration::from_millis(5000)`

| Text |
|---|
| the empty text |
| `[timeouts]` |
| `maxConcurrency = 1\n[timeouts]\ngitSeconds = 10` |

#### Scenario: Every timeout set
- **WHEN** `parse_config` reads `maxConcurrency = 3\n[timeouts]\nstaleLockSeconds = 3600\ntaskTimeoutSeconds = 2400\nverifyTimeoutSeconds = 900\nharnessPreflightSeconds = 20\nharnessKillGracePeriodMs = 2500\ngitSeconds = 15\ngitCommitSeconds = 180\ngitRemoteSeconds = 240\ngitWorktreeRemoveSeconds = 600\nchangeLockWaitSeconds = 45\nchangeLockRetryMs = 250\ntaskStallSeconds = 300\noutputPollMs = 50`
- **THEN** `max_concurrency` is 3 and `timeouts` holds, in field order, 3600 s, 2400 s, 900 s, 20 s, 2500 ms, 15 s, 180 s, 240 s, 600 s, 45 s, 250 ms, 300 s and 50 ms

#### Scenario: Timeout errors
- **WHEN** `parse_config` reads each text below
- **THEN** it returns the error in the table

| Text | Error |
|---|---|
| `maxConcurrency = 0` | `InvalidValue { key: "maxConcurrency", reason: "must be a positive integer" }` |
| `maxConcurrency = "3"` | `WrongType { key: "maxConcurrency", expected: "an integer" }` |
| `timeouts = 5` | `WrongType { key: "timeouts", expected: "a table" }` |
| `[timeouts]\ngitSecs = 5` | `UnknownKey { key: "timeouts.gitSecs" }` |
| `[timeouts]\ngitSeconds = 1.5` | `WrongType { key: "timeouts.gitSeconds", expected: "an integer" }` |
| `[timeouts]\ngitSeconds = -1` | `InvalidValue { key: "timeouts.gitSeconds", reason: "must be a positive integer" }` |
| `[timeouts]\nstaleLockSeconds = 0\ngitSeconds = 0` | `InvalidValue { key: "timeouts.staleLockSeconds", reason: "must be a positive integer" }` |
| `[timeouts]\nzzz = 1\ngitSeconds = 0` | `UnknownKey { key: "timeouts.zzz" }` |
| `[timeouts]\ngitWorktreeRemoveSeconds = 0` | `InvalidValue { key: "timeouts.gitWorktreeRemoveSeconds", reason: "must be a positive integer" }` |
| `[timeouts]\nchangeLockWaitSeconds = 0` | `InvalidValue { key: "timeouts.changeLockWaitSeconds", reason: "must be a positive integer" }` |
| `[timeouts]\nchangeLockRetryMs = "1"` | `WrongType { key: "timeouts.changeLockRetryMs", expected: "an integer" }` |
| `[timeouts]\ntaskStallSeconds = 0` | `InvalidValue { key: "timeouts.taskStallSeconds", reason: "must be a positive integer" }` |
| `[timeouts]\noutputPollMs = 0` | `InvalidValue { key: "timeouts.outputPollMs", reason: "must be a positive integer" }` |
