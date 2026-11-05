## ADDED Requirements

### Requirement: Supervision settings
`RunnerSettings` in `osq-kernel-runners` SHALL also hold `stall:
Option<Duration>`, how long a harness may write no output before it is
stopped, and `TaskRequest` SHALL also hold `record: Option<PathBuf>`, the
file where the harness records its process. `run_task` SHALL copy both
into each `StartRequest` it builds, as its fields `stall` and `record`,
for every start of the task. `HarnessExit` SHALL also hold `stalled:
bool`, true when the harness stopped the process because it stalled, and
a stalled exit SHALL be judged as the timed-out exit it also is.

#### Scenario: Stall and record reach each start
- **WHEN** `run_task` runs a task with a stall of 900 seconds and the record `/x/.run/running/1.process.json` on a fake harness that fails its first start and exits on its second, with one start retry
- **THEN** both start requests the fake harness receives hold `stall` 900 seconds and that `record`
