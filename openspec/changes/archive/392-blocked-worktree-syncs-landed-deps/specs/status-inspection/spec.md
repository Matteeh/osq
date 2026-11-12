## MODIFIED Requirements

### Requirement: Change next step
`readNextStep(projectRoot, folderPath, config)` SHALL return `{ state,
command, detail }` for an active or archived change. Unapproved, it SHALL be
`unplanned` when its verify is missing or the placeholder, else
`ready-for-approval`. Approved, it SHALL be `dead` for a dead or regressed task
or change, `blocked` for an unmet dependency that "Stack dependency state"
reads as other than `landed`, with `waiting for` and the command naming only
such dependencies, else `running`. With `vcs.enabled` off or `NoVcs`
selected, every unmet dependency counts. Archived, it SHALL
be `dead` when its derived state has `steering`, else `dead` when its
`.run/regressed/change.md` has reason `commit_failed`, as "Archived change
with a failed archive commit" says, else as "Landed next step reads the
default branch" says.

#### Scenario: Fresh template
- **WHEN** a change created by `osq plan` still has the placeholder verify
- **THEN** its next step is `unplanned` with command `osq plan <id>`

#### Scenario: Plain archived change
- **WHEN** an archived change's `archived` event carries `verification: { afterLanding: true, check: null }` and no `verification_recorded` event follows
- **THEN** its next step is `landed` with a null command

#### Scenario: Archived change that needs steering
- **WHEN** change 007 archived in its worktree and `osq land 007` recorded a `sync_conflict` stop on its branch
- **THEN** its next step is `dead` with command `osq plan 007` and detail `needs steering`

#### Scenario: Landed dependency is not waited for
- **WHEN** approved change `002-b`, with `depends_on: ["001"]`, runs in a worktree that has no `openspec/changes/archive/001-a`, and `001-a` is as the row says
- **THEN** `readNextStep` for `002-b` gives the row's next step:

| `001-a` | State | Command | Detail |
|---|---|---|---|
| archived on its branch and squash-merged into `main` | `running` | `osq show 002` | null |
| archived on its branch only | `blocked` | `osq show 001` | `waiting for 001` |
