## MODIFIED Requirements

### Requirement: Planner protocol rules in documentation and templates
The managed planner block in `PLANNER.md`, `templates/PLANNER.md`, and
`src/core/foundation/init-blocks.ts` SHALL encode slicing, detail, file tool,
change-level verify, final-tree verification, and task file-ownership rules.
Every task verify SHALL exercise its complete slice through a real entrypoint
and remain safely re-runnable against the final tree of the completed change.
A file SHALL belong to one task unless a later task must extend it; that later
task SHALL be ordered after the first owner, SHALL have the file in its own
`scope`, and the proposal SHALL identify the shared file.
The block SHALL state interactive planning and the `osq plan` handoff as
separate modes sharing the write-boundary, lint, and no-approval rules. It SHALL
state that the watcher runs the change-level `verify` after every task, so tasks
that pass only together are one task; that when a later task whose `scope`
covers an earlier done task's file changed it, and nothing else touched the
file, the watcher recertifies the earlier task itself if its `verify` still
passes, while any other change to an earlier done task's resolved `scope`
halts the change until a human runs `osq retry`; that globs resolve again at
every audit; that a preexisting test changes only with `tests.modify: true` and
the file in `scope`; and that `osq lint` enforces the configured limits on
scope patterns and acceptance lines. The block SHALL NOT tell planners to list
an expected `osq retry` for a shared file.
The block SHALL give the ownership of files as three rules, each its own
bullet: the default, how a later task extends an earlier task's file, and what
halts the change. It SHALL tell a planner whose task reads an outside program's
output to run that program first and make its real output the test's fixture,
and one that modifies a requirement an unlanded change already modifies to
depend on that change and start from its text.

#### Scenario: Managed block encodes planner discipline
- **WHEN** `PLANNER.md` or `MANAGED_PLANNER_BLOCK` is inspected
- **THEN** it requires complete real-entrypoint and final-tree verifies, forbids out-of-scope executor excuses, mandates acceptance lines and reuse names without signatures or numbered steps, requires single-task file ownership with ordered documented extensions, requires file tool usage, and places change-level verify immediately after the goal

#### Scenario: Managed block encodes between-task watcher rules
- **WHEN** `MANAGED_PLANNER_BLOCK` is inspected
- **THEN** its task rules state the change-level verify after every task, automatic recertification of a file extended by a later task that has it in scope, the scope-overlap halt resolved by `osq retry` for any other change, glob re-resolution, and the `tests.modify` rule

#### Scenario: Byte-equality test for planner templates
- **WHEN** `tests/init-planner.test.ts` executes
- **THEN** it asserts byte-for-byte equality between the `PLANNER.md` managed block, `templates/PLANNER.md`, and `MANAGED_PLANNER_BLOCK` in `src/core/foundation/init-blocks.ts`

#### Scenario: No expected retry for a shared file
- **WHEN** `MANAGED_PLANNER_BLOCK` is inspected
- **THEN** it doesn't contain `list the expected \`osq retry\``

#### Scenario: Managed block holds the plan mistakes rules
- **WHEN** `MANAGED_PLANNER_BLOCK`, `PLANNER.md` and `templates/PLANNER.md` are inspected with their line wrapping collapsed
- **THEN** each holds a bullet starting with every text below:

| Bullet |
|---|
| `- A file belongs to one task.` |
| `- When a later task must extend another task's file,` |
| `- Any other change to a done task's files halts the change` |
| `- When a task reads what an outside program prints,` |
| `- When an unlanded change already modifies a requirement this change modifies,` |
