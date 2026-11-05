## ADDED Requirements

### Requirement: Stalled task
`run` SHALL start pi with the config's `timeouts.task_stall` as the
runner's `stall` and `.run/running/<task>.process.json` in the change
folder as the task's `record`, beside the run lock, so the process record
is ignored by git as the lock is. A stalled exit SHALL die as `timeout`,
as rust-run "Executor start" says for a timeout, unless the result file was
written during the start, and its dead marker SHALL name the stall:
`---\nreason: timeout\n---\nTask stalled: no output for <n> seconds; osq
stopped its process group.\n`, with `<n>` the stall in whole seconds.
Every other dead marker keeps its text.

#### Scenario: A silent task stalls
- **WHEN** a test runs the "Run outcomes" mode `hang`, a fake pi that writes nothing for 10 seconds, with `osq.toml` holding `[timeouts]\ntaskStallSeconds = 1\ntaskTimeoutSeconds = 60`
- **THEN** the run fails as `run failed: task 1 of 001-a died: timeout` in under 8 seconds, `.run/dead/1.md` is the stall marker with `<n>` 1, and `.run/running/1.process.json` does not exist afterwards
