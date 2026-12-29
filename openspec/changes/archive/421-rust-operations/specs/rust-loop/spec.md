## ADDED Requirements

### Requirement: Operation entry point
`run_operation(features: &[Box<dyn Feature>], call: &Call) -> OperationRun`
in `osq-kernel-loop` SHALL be the one way an app runs an operation, as ADR
034 section 2 says. It calls `call` on the first feature whose
`operations()` lists the call's operation, or gives
`FeatureError::unknown_operation` with its name, calls no feature and
delivers nothing. After an operation whose access is `Read` it SHALL deliver
nothing, since a read makes no event and may run many times a minute. After
any other, whatever the result, it delivers events for the call's `root` as
rust-loop "Event delivery" says. It does not judge who may call; the app
does that.

`OperationRun` SHALL be public, derive `Debug`, `Clone`, `PartialEq` and
`Eq`, and hold `result: Result<Reply, FeatureError>`, and `failures` and
`warnings` as `CommandRun` does.

#### Scenario: Operations through the entry point
- **WHEN** `run_operation` runs the row's operation on a scratch root whose active change `001-a` has one undelivered `rejected` event, with the features `first`, which lists `read`, `plan`, `human` and `local`, each with the access of its name, and `second`, which lists `read` and `other`, both with `Read` access, and both of which react to `rejected`
- **THEN** it gives the row's result with no failures and no warnings, and the row's calls happen in order:

| Operation | Result | Calls |
|---|---|---|
| `read` | `first`'s reply | `first` answers |
| `plan` | `first`'s reply | `first` answers, `first` reacts, `second` reacts |
| `human` | `first`'s reply | `first` answers, `first` reacts, `second` reacts |
| `local` | `first`'s reply | `first` answers, `first` reacts, `second` reacts |
| `other` | `second`'s `Conflict` error | `second` answers |
| `nope` | `UnknownOperation` error displayed `unknown operation: nope` | none |

#### Scenario: Delivery reports of an operation
- **WHEN** a feature `sour`, whose `react` fails, answers an operation with `Plan` access on a root whose change `001-a` has a `change.jsonl` with the line `not json` and then one `rejected` line
- **THEN** the run holds the operation's reply, one failure that names `sour`, and one warning that byte 0 of `change.jsonl` was passed over
