# Spec Delta: rust-loop

## ADDED Requirements

### Requirement: Printed run
`CommandRun::printed(self) -> Printed` SHALL give what osq prints for a run,
and SHALL be the one place that decides it, for the command line and for a
server that runs a command for another machine. An `Output` gives its text as
`stdout`, its lines on `stderr` and its code. An error gives no `stdout`, its
lines and then its display on `stderr`, and the code 1. The warnings and then
the failures follow on `stderr`, and a failure makes the code 1. Every line of
`stderr` ends with a newline.

#### Scenario: Printed runs
- **WHEN** a test prints a run with the row's result, warnings and failures
- **THEN** it gives the row's streams and code:

| Result | Warnings | Failures | `stdout` | `stderr` | Code |
|---|---|---|---|---|---|
| `out\n` with the code 3 and the lines `a` and `b` | none | none | `out\n` | `a\nb\n` | 3 |
| `out\n` with the code 0 | `w1`, `w2` | one | `out\n` | `w1\nw2\n`, the failure's display and `\n` | 1 |
| `land` fails with `no` after the line `a` | `w1`, `w2` | one | empty | `a\nland failed: no\nw1\nw2\n`, the failure's display and `\n` | 1 |
| the same | none | none | empty | `a\nland failed: no\n` | 1 |
