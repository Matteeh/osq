## MODIFIED Requirements

### Requirement: Steering prompt
`plan <id>` on a change with triggers SHALL write `plan-prompt.md` into the
change's folder, in whichever tree it sits, as TypeScript's `planCommand`
writes it: the "Plan prompt" sections for the root and the change, with no
landed dependencies, the change's own `brief.md`, and the proposal's
`title`, or the id as given when the proposal has none; then an empty line
and the steering section TypeScript's `buildSteeringSection` gives, with no
newline at the end. The section's lines are:

- `## Steering`, an empty line, and
  `osq halted this change and asks you to revise its plan.`;
- per trigger, an empty line,
  `### <target> <trigger> (<reason>)`, `<target>` being `change` or
  `task <n>`, then `Evidence: <marker path>`, an empty line, and the
  marker's frontmatter body, trimmed, between two lines of three
  backticks. The marker is `.run/regressed/<target>.md` for a change or a
  regression and `.run/dead/<n>.md` otherwise, its path the change folder
  joined with it. With vcs on, a `requirement_changed` trigger's lines are
  followed by one block per changed requirement: an empty line,
  `#### <capability>: <requirement> on <branch>`, an empty line, then the
  requirement's `raw` text at `<branch>` between two lines of three
  backticks, or `Removed on <branch>.` when `<branch>` has no such
  requirement;
- an empty line, then
  `The change runs in <tree root>; read its code there. Edit only <change folder>.`;
- when a trigger is `conflict`, `requirement_changed`, or a `regression`
  with the reason `sync_verify_red`:
  `Approval merges <branch> into osq/<folder>, keeps each done task whose files did not conflict, and reopens the tasks that own a conflicted file and every task after them.`
  when one is `conflict`, else
  `Approval merges <branch> into osq/<folder> without running verify; add a task that makes the merged tree pass.`;
- `Approval stops the change for planning when a conflicted file lies in the change folder or no task's scope holds it, so give each conflicted file an owning task. Revise any task the conflict shows is wrong.`
  when a trigger is `conflict`, else
  `Done tasks stay done: <ids>. Add a task for new work instead of rewriting a done one.`,
  `<ids>` being the task ids with a done marker and no regressed marker,
  joined by `, `, or `none`;
- ``Run `osq lint <id>` and fix every finding. A human runs `osq approve <id>`, and the run continues from the first task that is not done.``,
  `<id>` being the folder's leading digits.

`<tree root>` is the root of the tree the change sits in. `<branch>` is
`main` with vcs off; with vcs on it is rust-vcs `default_branch` of a
`GitVcs` at the tree root with the config's `timeouts`, falling back to the
config's `vcs.defaultBranch`, else `main`. The changed requirements are
those TypeScript's `changedRequirements` gives: for each folder under the
change's `specs/`, sorted by name, whose `spec.md` reads, the names of its
rust-specs `parse_delta` `modified` blocks, then `removed`, then `renamed`
sources, each kept when the requirement's `raw` text in rust-specs
`parse_living_spec` of `openspec/specs/<capability>/spec.md` differs
between the base and `<branch>`, both read with rust-vcs `show`, a missing
file or requirement counting as no text. The base is the trimmed text of
`.run/requirements-base`, else of `.run/base`, when one is not blank; with
neither, the base side has no text. With vcs off no requirement block
follows a `requirement_changed` trigger.

#### Scenario: Steering equals TypeScript's
- **WHEN** `plan` runs with the row's id on a new copy of `crates/features/plan/tests/fixtures/steer-project/`, a copy of `openspec/changes/278-rust-plan-steer/fixture/steer-project/`
- **THEN** the output equals `<golden>.out.txt` and the change folder's `plan-prompt.md` equals `<golden>.prompt.txt` in `crates/features/plan/tests/fixtures/steer-golden/`, a copy of `openspec/changes/278-rust-plan-steer/golden/`, with the copy's root written `<root>`, and no other file in the copy changes:

| Id | Golden |
|---|---|
| `1` | `blocked-001` |
| `002` | `stuck-002` |
| `003-regression` | `regression-003` |
| `4` | `conflict-004` |
| `5` | `requirement-005` |
| `6` | `sync-red-006` |
| `7` | `many-007` |
| `10` | `untitled-010` |
