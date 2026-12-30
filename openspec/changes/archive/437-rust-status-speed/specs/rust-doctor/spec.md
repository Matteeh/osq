## MODIFIED Requirements

### Requirement: Doctor validator checks
After the `planning-prices` line, or the line before it when there is
none, `doctor` SHALL print the validator lines TypeScript's
`checkValidatorRuns`, `checkValidatorHarness` and `checkValidatorModel`
print, in that order. It prints none without a `validator` table or with
`validator.enabled` false.

1. `validator-runs`: rust-storage `validator_failing` over what
   rust-storage `read_archived_events` reads for the folders "Doctor change
   checks" lists, in listing order. When it gives a record, the line is
   `[fail] validator-runs: validator <the outcome's text> <runs>× in a row, last on <id>: <error> — update the <the validator harness's name> harness or change validator.model`,
   where `<id>` is the record's change folder's leading digits, or the
   whole folder name when it has none. Otherwise there is no line.
2. `validator-harness`: only when the validator's harness differs from the
   executor's, the harness lines "Doctor harness checks" gives for the
   validator's harness with the loaded config, without a containment
   line, each with `validator-` put before its name: `validator-harness`,
   then, after an `[ok]` one, `validator-harness-version` and, for `pi`
   with `pi.provider` set, `validator-harness-auth`.
3. `validator-model`: the executor's model is `executor.model`, else
   `pi.model` when the executor's harness is `pi`, else `default`. When
   the validator's harness and model equal the executor's, the line is
   `[warn] validator-model: validator uses the executor's harness and model (<harness>/<model>); its findings share the executor's blind spots`.
   Otherwise it is
   `[ok] validator-model: validator <validator harness>/<validator model>, executor <executor harness>/<executor model>`.

#### Scenario: Doctor validator lines
- **WHEN** `doctor` runs with no arguments on a new scratch root holding the managed files that "Doctor managed blocks" names, the row's `osq.toml`, the row's files written with a trailing newline, and the row's archived folders under `openspec/changes/archive/`, each holding `proposal.md` and `tasks.md`, both `x`, and its events in `.run/events/change.jsonl`. `<fake>` stands for the absolute path of `crates/features/doctor/tests/fixtures/fake-pi/doctor.sh`, `<missing p>` for `cannot start p: No such file or directory (os error 2)`, `<mock>` for `[executor]\nharness = "mock"`, `F(<time>, <outcome>, <output>)` for the event line `{"type":"validator_ran","timestamp":"<time>","data":{"outcome":"<outcome>","harness":"mock","model":"m","duration":2,"exitCode":1,"scenarios":5,"findings":[],"restored":[],"output":<output as a JSON string>}}`, and `F(<time>, <outcome>)` for the same line without `output`
- **THEN** the lines `doctor` returns, as its output or its failure message, that start with a status and `validator-` are exactly the row's lines, in order:

| osq.toml | Files and archived folders | Lines |
|---|---|---|
| `<mock>` | `007-seven`: `F(2026-10-15T15:16:11.198Z, failed, x)` | none |
| `<mock>\n\n[validator]\nenabled = false` | `007-seven`: `F(2026-10-15T15:16:11.198Z, failed, x)` | none |
| `<mock>\n\n[validator]\nharness = "mock"\nmodel = "m"` | `007-seven`: `F(2026-10-15T15:16:11.198Z, failed, \nmodel not found\nmore)`, `F(2026-10-15T16:16:11.198Z, timed_out)` | `[fail] validator-runs: validator timed_out 2× in a row, last on 007: timed_out — update the mock harness or change validator.model`, `[ok] validator-model: validator mock/m, executor mock/default` |
| `<mock>\n\n[validator]\nharness = "mock"\nmodel = "m"` | `008-eight`: `F(2026-10-15T15:16:11.198Z, failed, \nmodel not found\nmore)` | `[fail] validator-runs: validator failed 1× in a row, last on 008: model not found — update the mock harness or change validator.model`, `[ok] validator-model: validator mock/m, executor mock/default` |
| `<mock>\n\n[validator]\nharness = "claude"\nmodel = "opus"\n\n[claude]\nbin = "<fake>"` | `fake-pi-version` `2.1.300` | `[ok] validator-harness: <fake> 2.1.300`, `[ok] validator-harness-version: Claude Code 2.1.300 (minimum 2.1.278)`, `[ok] validator-model: validator claude/opus, executor mock/default` |
| `[executor]\nharness = "claude"\nmodel = "opus"\n\n[validator]\nharness = "claude"\nmodel = "opus"\n\n[claude]\nbin = "<fake>"` | `fake-pi-version` `2.1.300` | `[warn] validator-model: validator uses the executor's harness and model (claude/opus); its findings share the executor's blind spots` |
| `[executor]\nharness = "pi"\n\n[pi]\nbin = "<fake>"\nmodel = "deepseek-flash"\n\n[validator]\nharness = "claude"\nmodel = "opus"\n\n[claude]\nbin = "/nonexistent/claude"` | `fake-pi-version` `0.87.1` | `[fail] validator-harness: binary unavailable: /nonexistent/claude (<missing /nonexistent/claude>)`, `[ok] validator-model: validator claude/opus, executor pi/deepseek-flash` |
| `<mock>\n\n[validator]\nharness = "pi"\nmodel = "m"\n\n[pi]\nbin = "<fake>"\nprovider = "deepseek"` | `fake-pi-version` `0.87.1`, `fake-pi-auth` `{"status":"ready","provider":"deepseek"}` | `[ok] validator-harness: <fake> 0.87.1`, `[ok] validator-harness-version: Pi 0.87.1 (tested >=0.87.0 <0.88.0)`, `[ok] validator-harness-auth: deepseek credentials ready`, `[ok] validator-model: validator pi/m, executor mock/default` |
| `[executor]\nharness = "opencode"\n\n[opencode]\nbin = "/nonexistent/opencode"\n\n[validator]\nharness = "opencode"\nmodel = "deepseek/deepseek-flash"` | none | `[warn] validator-model: validator uses the executor's harness and model (opencode/deepseek/deepseek-flash); its findings share the executor's blind spots` |
