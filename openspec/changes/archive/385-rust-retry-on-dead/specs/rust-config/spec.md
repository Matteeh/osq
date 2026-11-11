## MODIFIED Requirements

### Requirement: Gate settings
`gates` SHALL be a table read into `Config.gates`, a `Gates` struct
deriving `Debug`, `Clone`, `Copy`, `PartialEq` and `Eq`, as TypeScript
merges `gates` over `DEFAULT_GATES_CONFIG`. Its keys, in reading order, are:

- `autoRetries`, read into `auto_retries: u64`, the automatic retries the
  retry feature may spend on a dead task since its approval or last manual
  retry, with TypeScript's default 1;
- `commitRetries`, read into `commit_retries: u64`, the catch-ups a run may
  try after a `commit_failed` halt, with TypeScript's default 2;
- `providerRetries`, read into `provider_retries: u64`, the automatic
  retries a `provider_unavailable` death may get, with TypeScript's
  default 3;
- `providerRetryDelaySeconds`, read into `provider_retry_delay: Duration`
  as that many seconds, the wait after such a death, with TypeScript's
  default 300.

Each default is a named constant in the config crate and applies when the
key is unset, so an absent `gates` table gives `Gates::default()`. Unlike
the shared integer rule, 0 is allowed for each key: a value that is not a
TOML integer is `WrongType` with `an integer`, and a negative one is
`InvalidValue` with reason `must be a non-negative integer`. Any other key
in `gates`, TypeScript's other gates included, is `UnknownKey`.

#### Scenario: Gate values
- **WHEN** `parse_config` reads the row's text
- **THEN** it returns the row's result, where a number is `Config.gates.commit_retries`:

| Text | Result |
|---|---|
| `` | 2 |
| `[gates]` | 2 |
| `[gates]\ncommitRetries = 0` | 0 |
| `[gates]\ncommitRetries = 5` | 5 |
| `[gates]\ncommitRetries = -1` | `InvalidValue { key: "gates.commitRetries", reason: "must be a non-negative integer" }` |
| `[gates]\ncommitRetries = "2"` | `WrongType { key: "gates.commitRetries", expected: "an integer" }` |
| `[gates]\ncommitRetries = 1.5` | `WrongType { key: "gates.commitRetries", expected: "an integer" }` |
| `[gates]\nbaselineVerify = "pnpm verify"` | `UnknownKey { key: "gates.baselineVerify" }` |
| `gates = 1` | `WrongType { key: "gates", expected: "a table" }` |

#### Scenario: Retry gate values
- **WHEN** `parse_config` reads the row's text
- **THEN** it returns the row's result, where three values are `Config.gates`' `auto_retries`, `provider_retries` and `provider_retry_delay` in seconds, and `commit_retries` is 2 in every such row:

| Text | Result |
|---|---|
| `` | 1, 3, 300 |
| `[gates]` | 1, 3, 300 |
| `[gates]\nautoRetries = 0\nproviderRetries = 0\nproviderRetryDelaySeconds = 0` | 0, 0, 0 |
| `[gates]\nautoRetries = 4` | 4, 3, 300 |
| `[gates]\nproviderRetries = 5` | 1, 5, 300 |
| `[gates]\nproviderRetryDelaySeconds = 120` | 1, 3, 120 |
| `[gates]\nautoRetries = -1` | `InvalidValue { key: "gates.autoRetries", reason: "must be a non-negative integer" }` |
| `[gates]\nproviderRetries = -1` | `InvalidValue { key: "gates.providerRetries", reason: "must be a non-negative integer" }` |
| `[gates]\nproviderRetryDelaySeconds = -1` | `InvalidValue { key: "gates.providerRetryDelaySeconds", reason: "must be a non-negative integer" }` |
| `[gates]\nautoRetries = "1"` | `WrongType { key: "gates.autoRetries", expected: "an integer" }` |
| `[gates]\nproviderRetries = 1.5` | `WrongType { key: "gates.providerRetries", expected: "an integer" }` |
| `[gates]\nproviderRetryDelaySeconds = "300"` | `WrongType { key: "gates.providerRetryDelaySeconds", expected: "an integer" }` |
| `[gates]\nproviderRetryDelaySeconds = "x"\ncommitRetries = -1\nautoRetries = "x"` | `WrongType { key: "gates.autoRetries", expected: "an integer" }` |
| `[gates]\nproviderRetryDelaySeconds = "x"\nproviderRetries = -1\ncommitRetries = -1` | `InvalidValue { key: "gates.commitRetries", reason: "must be a non-negative integer" }` |
| `[gates]\nproviderRetryDelaySeconds = "x"\nproviderRetries = -1` | `InvalidValue { key: "gates.providerRetries", reason: "must be a non-negative integer" }` |
