## ADDED Requirements

### Requirement: Output and adoption settings
`TaskRequest` in `osq-kernel-runners` SHALL also hold `output:
Option<PathBuf>`, the stem of the files the harness writes its program's
output and exit code to, and `adopt: bool`, true when the harness follows
the program its record names instead of starting one, as ADR 032 section 3
decides. `run_task` SHALL copy both into each `StartRequest` it builds, as
its fields `output` and `adopt`, for every start of the task. A request
without `output` and with `adopt` false runs as before.

#### Scenario: Output and adoption reach each start
- **WHEN** `run_task` runs a task with the output `/x/.run/output/1`, `adopt` true and the record `/x/.run/running/1.process.json` on a fake harness that fails its first start and exits on its second, with one start retry
- **THEN** both start requests the fake harness receives hold that `output`, `adopt` true and that `record`
