## ADDED Requirements

### Requirement: Plan run lint reaction
The lint feature's `reacts_to` SHALL give `EventKind::PlanRan`, and its
reaction SHALL lint a change a headless planner changed, as ADR 019
decision 7 and ADR 031 section 1 say. For a delivered `plan_ran` event
whose `outcome` is `planned`, while the change's rust-storage
`read_plan_run_record` gives a `running` record, it SHALL:

1. check the change as `osq lint <id>` checks it, the findings of "Lint
   findings", "Lint errors" and every other per-change lint requirement;
2. write `.run/plan-run.md` through rust-storage `write_plan_run` with the
   outcome `ready` when no finding is an error and `lint_red` otherwise,
   the event's `changed`, `at` the reaction's time, no `pid`, the text of
   `change_folder_seal` for the folder as `hash`, and for `lint_red` the
   detail of one line `- <message>` per error finding, in the order lint
   reports them;
3. append a `plan_linted` event to the change folder's
   `.run/events/change.jsonl` through rust-storage `append_line`, with the
   same outcome and the error messages as `errors`.

It SHALL do nothing for another event kind, another `outcome`, or a record
that is missing or not `running`, so a second delivery of the same event
writes nothing. Warnings never make the outcome `lint_red`.

#### Scenario: A planned change is linted once
- **WHEN** a test runs `run_command` with the lint feature and a feature that appends the row's `plan_ran` event to change `001-a`, on a root whose `001-a` has a `running` plan-run record and the row's plan, and then delivers the same event again
- **THEN** `.run/plan-run.md` and the `plan_linted` lines are the row's after the first delivery, and the second delivery changes neither:

| Event outcome | Plan | Record after | `plan_linted` lines |
|---|---|---|---|
| `planned` | lints clean | `ready`, the event's changed paths, hash the folder's seal text, no detail | one, `ready`, no errors |
| `planned` | a proposal with no `## Surface` section | `lint_red`, the event's changed paths, detail one `- ` line per error | one, `lint_red`, the same errors |
| `unchanged` | lints clean | the `running` record, unchanged | none |
| `failed` | lints clean | the `running` record, unchanged | none |
