## MODIFIED Requirements

### Requirement: Stacked approval
With `vcs.enabled` and `GitVcs` selected, when `awaitedForApproval` returns
any entry, approve SHALL, after lint, the refusals, and the review, record a
stacked approval instead of creating a branch. It SHALL delete any stacked
approval of the folder, copy the checkout's folder to
`<changes>/<folder>` inside the stacked approval directory "Worktree
location" gives, and in that copy append observed planning records, write
`.run/approved` with the checkout copy's hash, the manifest, and
`.run/approver` as "Approval into a worktree" does, and last write
`.run/stacked-on` with `formatStackedOn` of the entries, in the order
`awaitedForApproval` returns them: one `<dependency folder> <approved hash>`
line per awaited `depends_on` entry, then one
`<folder> <approved hash> overlap <capabilities>` line per overlap entry. It
SHALL write that file whole, by writing `.run/stacked-on.tmp` and renaming
it to `.run/stacked-on`, because "Stacked cut" waits while a stacked copy
has no `.run/stacked-on` and decides from its lines once it exists. It
SHALL create no branch, worktree, or commit, SHALL then remove the
checkout's folder as "Checkout copy removed at approval" says, SHALL write
nothing else to the checkout, and SHALL print `  Waiting for: <folders>`,
comma-separated, then for each overlap entry
`  Runs after <folder>, which also writes <capabilities>`, the capabilities
joined with `, `, then `  Stacked: <path>`. The approve result SHALL carry
the entries as `waitingFor`, the folders, and `overlaps`, each
`{ folder, capabilities }`. When no entry is returned, approve SHALL approve
into a worktree as "Approval into a worktree" says and then delete any
stacked approval of the folder. When the change locations module finds the
change in a stacked tree, approve SHALL first restore it to the checkout as
"Stacked draft restore" says, then lint, review, hash, and approve that
draft as above. When that approval fails, approve SHALL remove the restored
draft, so the stacked approval stays the change's only copy, unchanged.

#### Scenario: Approve a dependent of a running change
- **WHEN** `001-a` was approved into a worktree and the lint-clean draft `002-b` with `depends_on: ["001"]` is approved
- **THEN** approve prints `  Waiting for: 001-a` and `  Stacked: ` with the stacked path, that path holds `002-b` with `.run/approved`, `.run/approver`, and `.run/stacked-on` reading `001-a <001-a's hash>`, no branch `osq/002-b` exists, and the checkout no longer holds `002-b`

#### Scenario: Dependency already landed
- **WHEN** the default branch holds `001-a`'s archive and `002-b` is approved
- **THEN** approve creates `osq/002-b` and its worktree as before and prints no `Waiting for` line

#### Scenario: Approve a stacked change again
- **WHEN** `002-b` is stacked, a task file in its stacked copy is edited, and `002-b` is approved again
- **THEN** the stacked approval's `.run/approved` holds the edited copy's new hash and the edited task file, and the checkout holds no `002-b`

#### Scenario: Approve again after the dependency is rejected
- **WHEN** `002-b` is stacked on `001-a`, `001-a` is rejected on its branch, and `002-b` is approved again
- **THEN** approve creates `osq/002-b` at HEAD with its worktree, the stacked approval directory of `002-b` no longer exists, the worktree's `002-b` has no `.run/stacked-on`, and the checkout holds no `002-b`

#### Scenario: Approve a change that overlaps a running one
- **WHEN** `001-a`, which writes `orders`, was approved into a worktree, and the lint-clean draft `002-b` with `depends_on: []`, which also writes `orders`, is approved
- **THEN** approve prints `  Waiting for: 001-a`, `  Runs after 001-a, which also writes orders` and `  Stacked: ` with the stacked path, `.run/stacked-on` there reads `001-a <001-a's hash> overlap orders`, the result's `overlaps` is `[{ folder: '001-a', capabilities: ['orders'] }]`, and no branch `osq/002-b` exists

#### Scenario: Approve a change that shares no capability
- **WHEN** `001-a`, which writes `orders`, was approved into a worktree, and the draft `002-b`, which writes only `billing`, is approved
- **THEN** approve creates `osq/002-b` and its worktree from HEAD and prints no `Waiting for` or `Runs after` line

#### Scenario: Stacked-on written last and whole
- **WHEN** `001-a` was approved into a worktree and `002-b` with `depends_on: ["001"]` is approved
- **THEN** the stacked copy holds `.run/stacked-on` reading `001-a <001-a's hash>` and no `.run/stacked-on.tmp`, and the modification time of `.run/stacked-on` is no earlier than that of `.run/approved` and `.run/approver`
