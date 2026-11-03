## MODIFIED Requirements

### Requirement: Land refusals
`landChange` in `src/core/vcs/land.ts` SHALL refuse, writing nothing, in this
order:

- With `vcs.enabled` off or `NoVcs` selected: `osq land needs vcs.enabled and
  git`.
- Every refusal of "Squash commit message" for the id, with its message,
  unless the change has already landed, as "Land cleanup" says.
- When the checkout's HEAD is not on the default branch: `osq land runs on
  <default branch>; the checkout is on <branch>`, or `on a detached HEAD`.
- When the worktree's `status` lists any entry: `<worktree> has uncommitted
  changes: <paths>; commit or discard them first`.
- When the change has not landed and its derived state has `steering`, as the
  status-inspection requirement "Steering triggers" defines it: `<folder>
  needs steering: <describeTrigger of its first trigger>; run osq plan <id>`.
  When that first trigger targets `change` with trigger `regression` and
  reason `sync_verify_red`, the text after `; ` SHALL instead be `run osq
  retry <id> change when the red verify came from outside the change, or osq
  plan <id> when the change itself must change`.
- When another change that archived in an osq worktree and has not landed has
  an earlier `archived` event than this change, as `readLandedAt` reads it,
  and writes a delta for a capability this change also writes: `<other folder>
  archived before <folder> and also writes <capabilities>; land it first`. A
  change with no `archived` event SHALL not be compared. A change stacked on
  this change SHALL not be compared either: one whose `.run/stacked-on` names
  this change, or names a change that is itself stacked on this change, as
  read from the archived folders of the changes archived in osq worktrees.

Uncommitted changes in the checkout SHALL NOT refuse a land. "Land from the
verified tree" stops only for those in files the land writes.

#### Scenario: Modified tracked file
- **WHEN** the checkout has a modified tracked file `README.md` that the change does not touch, and an untracked draft folder
- **THEN** `osq land` lands the change, and `README.md` keeps its edit

#### Scenario: Untracked draft only
- **WHEN** the checkout's only change is an untracked draft folder of another change
- **THEN** `osq land` lands the change

#### Scenario: Off the default branch
- **WHEN** the checkout is on branch `feature`
- **THEN** `osq land` refuses with `osq land runs on main; the checkout is on feature`

#### Scenario: Edited worktree
- **WHEN** the change's worktree has an untracked file `notes.txt`
- **THEN** `osq land` refuses naming `notes.txt`, and writes nothing

#### Scenario: Recorded stop refuses the next land
- **WHEN** an earlier `osq land <id>` recorded a `sync_conflict` stop on the change's branch, and `osq land <id>` runs again
- **THEN** it refuses with `<folder> needs steering: change conflict (sync_conflict); run osq plan <id>`, and the branch tip is unchanged

#### Scenario: Recorded red verify refuses the next land
- **WHEN** change 001, in folder `001-order-flow`, archived in its worktree, the default branch then added a file that makes its verify exit 1, `osq land 001` stopped with `sync_verify_red`, and `osq land 001` runs again
- **THEN** it exits 1 with stderr `001-order-flow needs steering: change regression (sync_verify_red); run osq retry 001 change when the red verify came from outside the change, or osq plan 001 when the change itself must change`, and the branch tip is unchanged

#### Scenario: Earlier change shares a capability
- **WHEN** `001` and `002` both archived and neither has landed, `001` archived first, both write `orders`, and `osq land 002` runs
- **THEN** it refuses with `001-<words> archived before 002-<words> and also writes orders; land it first`

#### Scenario: Earlier change on other capabilities
- **WHEN** `001` archived first and writes only `billing`, and `002` writes only `orders`
- **THEN** `osq land 002` lands `002`

#### Scenario: Earlier change stacked on this one
- **WHEN** `002`'s archived `.run/stacked-on` names `001`, both write `orders`, neither has landed, `002`'s `archived` event is earlier than `001`'s, as after `001` was steered and archived again, and `osq land 001` runs
- **THEN** it lands `001`, and `osq land 002` then lands `002`

#### Scenario: Earlier change stacked through another
- **WHEN** `003`'s archived `.run/stacked-on` names `002`, `002`'s names `001`, `001` and `003` both write `orders`, none has landed, `003`'s `archived` event is earlier than `001`'s, and `osq land 001` runs
- **THEN** it lands `001`
