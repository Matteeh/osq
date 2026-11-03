## ADDED Requirements

### Requirement: Stderr lines on the command line
`run_cli` SHALL put a command's stderr lines on stderr before anything else
it writes there: each line of an `Output`'s `stderr`, or of a
`FeatureError`'s `stderr()`, followed by `\n`, in order. The rest of
"Command dispatch" follows unchanged: the error's display, delivery
warnings and reaction failures come after them, and the stderr lines never
change stdout or the code.

#### Scenario: Stderr lines through run_cli
- **WHEN** `run_cli` runs with one test feature listing `say`, whose `run` returns the row's result, and the argument `say`
- **THEN** it returns the row's stdout, stderr and code:

| Result | Stdout | Stderr | Code |
|---|---|---|---|
| `Output::text("done\n").with_stderr(["step one", "step two"])` | `done\n` | `step one\nstep two\n` | 0 |
| `Output::with_code("", 1).with_stderr(["why"])` | empty | `why\n` | 1 |
| `FeatureError::failed("say", "stopped").with_stderr(["step one"])` | empty | `step one\nsay failed: stopped\n` | 1 |
