## MODIFIED Requirements

### Requirement: Watch settings
`parse_config` SHALL read the `[watch]` table. Its key `pollSeconds` is how
long the Rust loop sleeps at most between passes, as ADR 032 section 4
decides: a positive integer of seconds, 30 when absent. It has no
TypeScript counterpart, since the TypeScript watcher polls every second.
The table's other keys are the watch service's, with ADR 012's names and
TypeScript's defaults, as ADR 032 section 6 says, each a positive integer:

| Key | Field | Default |
|---|---|---|
| `pollSeconds` | `poll`, a `Duration` | 30 seconds |
| `restartDelaySeconds` | `restart_delay`, a `Duration` | 5 seconds |
| `restartMaxDelaySeconds` | `restart_max_delay`, a `Duration` | 300 seconds |
| `stopWaitSeconds` | `stop_wait`, a `Duration` | 15 seconds |
| `logMaxBytes` | `log_max_bytes`, a `u64` | 10485760 |

`Config.watch` SHALL be a `WatchConfig` with those five fields, in the
table's order, exported from the crate root and deriving `Debug`, `Clone`,
`Copy`, `PartialEq` and `Eq`. The keys are read in the table's order. Zero
or a negative value SHALL be `InvalidValue` with the key, such as
`watch.pollSeconds`, and the reason `must be a positive integer`, and the
table's other errors are those every table gives. TypeScript's
`buildSettleSeconds` is not a key, since the Rust loop reads the installed
binary and waits for no build to settle.

#### Scenario: Watch poll
- **WHEN** `parse_config` reads each text below
- **THEN** it returns the result in the table

| Text | Result |
|---|---|
| empty | `watch.poll` is `Duration::from_secs(30)` |
| `[watch]` | `watch.poll` is `Duration::from_secs(30)` |
| `[watch]\npollSeconds = 5` | `watch.poll` is `Duration::from_secs(5)` |
| `[watch]\npollSeconds = 0` | `InvalidValue { key: "watch.pollSeconds", reason: "must be a positive integer" }` |
| `[watch]\npollSeconds = "5"` | `WrongType { key: "watch.pollSeconds", expected: "an integer" }` |
| `[watch]\npoll = 5` | `UnknownKey { key: "watch.poll" }` |
| `watch = 5` | `WrongType { key: "watch", expected: "a table" }` |

#### Scenario: Watch service keys
- **WHEN** `parse_config` reads each text below
- **THEN** it returns the result in the table

| Text | Result |
|---|---|
| empty | `watch` is `WatchConfig::default()`: `poll` 30 seconds, `restart_delay` 5 seconds, `restart_max_delay` 300 seconds, `stop_wait` 15 seconds, `log_max_bytes` 10485760 |
| `[watch]\nrestartDelaySeconds = 1\nrestartMaxDelaySeconds = 2\nstopWaitSeconds = 3\nlogMaxBytes = 4` | `poll` 30 seconds, `restart_delay` 1 second, `restart_max_delay` 2 seconds, `stop_wait` 3 seconds, `log_max_bytes` 4 |
| `[watch]\nrestartDelaySeconds = 0` | `InvalidValue { key: "watch.restartDelaySeconds", reason: "must be a positive integer" }` |
| `[watch]\nrestartMaxDelaySeconds = 0` | `InvalidValue { key: "watch.restartMaxDelaySeconds", reason: "must be a positive integer" }` |
| `[watch]\nstopWaitSeconds = -1` | `InvalidValue { key: "watch.stopWaitSeconds", reason: "must be a positive integer" }` |
| `[watch]\nlogMaxBytes = "big"` | `WrongType { key: "watch.logMaxBytes", expected: "an integer" }` |
| `[watch]\nbuildSettleSeconds = 10` | `UnknownKey { key: "watch.buildSettleSeconds" }` |
