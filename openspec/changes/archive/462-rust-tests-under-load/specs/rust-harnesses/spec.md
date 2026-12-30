# Spec Delta: rust-harnesses

## MODIFIED Requirements

### Requirement: Recorded verify
`run_verify_recorded(request: &VerifyRequest, record: &Path) ->
Result<VerifyOutcome, ProcessError>` in `osq-kernel-harnesses` SHALL behave
as `run_verify` and also write the shell's process record at `record` right
after the shell starts, as "Process records" writes one, and remove it when
the run ends, so the loop can stop a verify whose osq died (rust-loop
"Stray groups"). `run_verify` SHALL keep writing no record.

#### Scenario: Verify record while running
- **WHEN** `run_verify_recorded` runs the command `i=0; while [ $i -lt 100 ] && [ ! -s "$RECORD" ]; do sleep 0.1; i=$((i+1)); done; cat "$RECORD"` with `RECORD` in `extra_env` set to the record path, under a new temporary folder
- **THEN** the outcome has exit code 0 and its output is one JSON object whose `pid` and `pgid` are equal and whose `startTicks` is a number, and after the run returns the record file is gone

#### Scenario: Verify without a record
- **WHEN** `run_verify` runs `echo ok` in a new temporary folder
- **THEN** the outcome's output is `ok\n` and the folder holds no file
