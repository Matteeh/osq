## ADDED Requirements

### Requirement: Sync and message stderr lines
`sync` SHALL sync through `sync_change_reporting` and return the lines it
reports as stderr lines, on its `Output` when it succeeds and on its
`FeatureError` through `with_stderr` when the sync stops or fails after
reporting. `message` SHALL return the stderr line `Branch: osq/<folder>`
with its land message. Every other stderr line, and each command's stdout,
exit code and error display, SHALL stay as "Sync command" and "Message
command" say.

#### Scenario: Sync and message on stderr
- **WHEN** `LandFeature::new()` runs the row's command with the argument `001` on a scratch repository with git and `vcs.enabled` on, whose archived worktree change `001-orders` has one task and the verify `node verify.cjs`
- **THEN** the result's stderr lines are the row's, and its stdout or error is what the command gave before this change:

| Command | Repository | Stderr lines |
|---|---|---|
| `sync` | `main` gained one commit that touches no file of the change | `main has 1 new commit; merging into osq/001-orders and running verify: node verify.cjs` |
| `sync` | `main` already merged | none |
| `sync` | `main` gained one commit that changes `src/one.txt`, which the change's task also changed | `main has 1 new commit; merging into osq/001-orders and running verify: node verify.cjs`, on the error |
| `message` | `main` already merged | `Branch: osq/001-orders` |
