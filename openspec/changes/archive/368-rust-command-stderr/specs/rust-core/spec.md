## ADDED Requirements

### Requirement: Stderr lines
`Output` SHALL hold `stderr: Vec<String>`, the lines a command prints on
stderr, each without its line break; `Output::text` and `Output::with_code`
SHALL give it empty. `Output::with_stderr(self, lines)` SHALL return the
output with `stderr` set to `lines` and every other field kept.
`FeatureError::with_stderr(self, lines)` SHALL return a `Failed` error that
keeps those lines and is otherwise equal, and SHALL return any other error
unchanged. `FeatureError::stderr(&self) -> &[String]` SHALL give a `Failed`
error's kept lines, and an empty slice for every other error and for a
`Failed` error built without them. A `FeatureError`'s display SHALL not
change.

#### Scenario: Stderr lines on output and errors
- **WHEN** the call in the row runs in a test outside `osq-core`
- **THEN** the value's stderr lines and display are the row's:

| Call | Stderr lines | Display |
|---|---|---|
| `Output::text("a")` | none | not shown |
| `Output::with_code("a", 1).with_stderr(["one", "two"])` | `one`, `two`, with `text` `a` and `code` 1 | not shown |
| `FeatureError::failed("sync", "stopped")` | none | `sync failed: stopped` |
| `FeatureError::failed("sync", "stopped").with_stderr(["main has 1 new commit"])` | `main has 1 new commit` | `sync failed: stopped` |
| `FeatureError::usage("sync", "needs an id").with_stderr(["x"])` | none | `usage of sync: needs an id` |
