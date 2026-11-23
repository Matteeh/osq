## ADDED Requirements

### Requirement: Live planner refusal
After "Approve lookup" finds the change and before it reads anything else
or writes anything, `approve` SHALL refuse a change whose rust-storage
`read_plan_run`, with the proc root `/proc`, gives a `running` record, as
ADR 019 decision 8 says. The refusal is `FeatureError::failed` with the
command `approve` and TypeScript's message
`a planner is running for <folder> since <at>; approve after it finishes`,
where `<at>` is the record's `at` written `YYYY-MM-DD HH:MM UTC`, as
TypeScript's `formatPauseUntil` writes it.

#### Scenario: Approve waits for a live planner
- **WHEN** a test runs `approve 001` on a root whose unapproved change `001-a` lints clean, with the row's `.run/plan-run.md`
- **THEN** it gives the row's result:

| Record | Result |
|---|---|
| none | `001-a` is approved |
| `running`, at `2026-11-21T10:05:00.000Z`, pid of the test process | `Failed` for `approve` with `a planner is running for 001-a since 2026-11-21 10:05 UTC; approve after it finishes`, and no `.run/approved` |
| `running`, at `2026-11-21T10:05:00.000Z`, a pid no process has | `001-a` is approved |
| `ready`, with the folder's seal text as hash | `001-a` is approved |
