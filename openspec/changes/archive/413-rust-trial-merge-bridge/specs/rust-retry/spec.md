## MODIFIED Requirements

### Requirement: Conflict reaction
For a `conflict_found` event delivered to a change folder, `react` SHALL
do what ADR 031 section 4 says must follow a conflict the loop found: the
change yields to the default branch, reopening the tasks that own the
conflicted files, or stops for planning. With `<tree>` the folder's
parent's parent's parent, `<rel>` the folder's path relative to `<tree>`,
`<id>` the folder name's leading digits, `<default>` the default branch as
rust-run "Run sync" names it, and every git step through a `GitVcs` at
`<tree>` with the config's `timeouts`, `react` SHALL, in this order:

1. give an `Output` with empty text and write nothing when the config's
   `vcs.enabled` is off or rust-vcs `project_git_root` gives no root; when
   `<tree>` is the reaction's root, so the change is not in an osq
   worktree; when the event's `against` is not `<default>`; when the
   folder's `.run/regressed/change.md` exists; or when rust-sync
   `TrialMerge::conflicts`, for `<tree>` and the config's `timeouts`, with
   `osq/<folder>` as `ours`, `<default>` as `theirs` and the folder gives no
   path;
2. take `<paths>` from that trial merge, not from the event, since the
   default branch may have moved, and split them as rust-approve "Conflict
   reopen" does: a task owns a path when rust-core `scope_covers_path`
   gives true for its task file's `scope` and the path;
3. when a path in `<paths>` is `<rel>` or lies under it, or no task owns
   it, record a stop and give an `Output` with empty text, leaving the
   branch and every done marker as they were. The stop is
   `.run/regressed/change.md` holding
   `---\nreason: sync_conflict\n---\n<message>\n` and one rust-core
   `regressed` event line appended to `.run/events/change.jsonl` with the
   time now, the `task` `change`, the `reason` `sync_conflict` and the
   `output` `<message>`, with no other field and neither file committed,
   where `<message>` is
   `<folder>: <those paths> conflict with <default>, and no task's scope holds them; run osq plan <id> so a task owns each file, then approve the revised plan`
   and `<those paths>` are those paths in `<paths>`'s order joined by `, `;
4. otherwise run rust-sync `sync_change_taking_default` with a
   `SyncRequest` for `<tree>`, the folder, `SyncKind::Active`, `<default>`,
   the config's `vcs`, `timeouts` and `limits`, and
   `SyncOptions { records: false, verify: false, tasks: None }`, and
   `<paths>`. `Synced` records `commit` for `<tree>` as rust-approve
   "Default-branch approval" step 9 does. A stop it gives is recorded as
   step 3 records one, with the stop's reason and message, and `react`
   gives an `Output` with empty text, reopening nothing;
5. reopen every done task from `<first>` on, in task order, where
   `<first>` is the first task in task order that owns a path in `<paths>`
   and a done task is one with a `.run/done/<n>`: its `.run/done/<n>` is
   renamed to `.run/done/<n>.<ordinal>`, where `<ordinal>` is one more than
   the highest `<k>` of any `<n>.<k>.md` in `.run/dead/` or
   `.run/regressed/` and any `<n>.<k>` in `.run/done/`, or 1, and
   `.run/events/<n>.jsonl` gains one rust-core `retry` event line with the
   time now, the `target` `<n>`, the `reason` `sync_conflict`, the
   `attempt` `<ordinal>` plus one and no `automatic` key;
6. refresh every other `.run/done/<n>` marker as rust-approve
   "Default-branch approval" step 10 does, and give an `Output` with empty
   text.

A conflict against a change that has not landed waits: only the default
branch can be merged, so step 1 passes over an event whose `against` is
another change's branch. When that change lands, the loop's next pass
finds the conflict against `<default>` and records a new event, which this
reaction handles. A second delivery changes nothing: the handled conflict
no longer shows in the trial merge, and a stopped change holds its marker.
A `VcsError` or a write error SHALL fail the reaction with its display.

#### Scenario: Owned conflicts reopen the owning tasks
- **WHEN** a test builds a git repository whose `main` holds `osq.toml` with `[vcs]`, `enabled = true` and an `author`, and `src/alpha.txt`, `src/beta.txt` and `src/gamma.txt` each holding `base\n`, adds an osq worktree on the branch `osq/001-a` whose commit `osq: 001 approved` holds the change folder `openspec/changes/001-a` with `tasks/1.md`, `tasks/2.md` and `tasks/3.md`, whose scopes are `src/alpha.txt`, `src/beta.txt` and `src/gamma.txt`, and `.run/approved` with the folder's seal, then commits on the branch each of the row's files holding `branch\n` and a `.run/done/<n>` for each of the row's done tasks, each an empty file, then commits on `main` each of the row's files holding `main\n`, and runs `react` with a `conflict_found` event whose `against` is `main` and whose `paths` are the row's files, then runs it again
- **THEN** the first run gives an `Output` with empty text; the tip of `osq/001-a` is `osq: 001 sync main`, a merge whose second parent is `main`'s tip and whose tree holds each of the row's files with `main\n`; each reopened task's `.run/done/<n>.1` exists, its `.run/done/<n>` does not, and its `.run/events/<n>.jsonl` holds one `retry` line with the `target` `<n>`, the `reason` `sync_conflict`, the `attempt` 2 and no `automatic` key; each kept task's `.run/done/<n>` exists and it has no event file; no `.run/regressed` folder exists; and the second run gives an `Output` with empty text and leaves the branch's tip and every file under `.run/` as they were:

| Files | Done tasks | Reopened | Kept |
|---|---|---|---|
| `src/beta.txt` | 1, 2, 3 | 2, 3 | 1 |
| `src/gamma.txt` | 1, 2, 3 | 3 | 1, 2 |
| `src/alpha.txt`, `src/gamma.txt` | 1, 2, 3 | 1, 2, 3 | none |
| `src/beta.txt` | 1 | none | 1 |

#### Scenario: Conflicts no task owns stop the change for planning
- **WHEN** a test builds the repository of "Owned conflicts reopen the owning tasks" with the done tasks 1, 2 and 3, where the branch's commit and `main`'s commit each write the row's file with their own text, and runs `react` with a `conflict_found` event whose `against` is `main` and whose `paths` hold the row's file, then runs it again
- **THEN** each run gives an `Output` with empty text; after the first, the tip of `osq/001-a` is the branch's own commit with no merge in progress, every `.run/done/<n>` keeps its bytes, `.run/regressed/change.md` holds `---\nreason: sync_conflict\n---\n`, the row's message and `\n`, and `.run/events/change.jsonl` ends with one `regressed` line whose `task` is `change`, whose `reason` is `sync_conflict` and whose `output` is the row's message; and the second run leaves every file under `.run/` as it was:

| File | Message |
|---|---|
| `src/delta.txt` | `001-a: src/delta.txt conflict with main, and no task's scope holds them; run osq plan 001 so a task owns each file, then approve the revised plan` |
| `openspec/changes/001-a/notes.md` | `001-a: openspec/changes/001-a/notes.md conflict with main, and no task's scope holds them; run osq plan 001 so a task owns each file, then approve the revised plan` |

#### Scenario: Conflicts that wait or are gone
- **WHEN** a test builds the repository of "Owned conflicts reopen the owning tasks" with the files `src/beta.txt` and the done tasks 1, 2 and 3, makes the row's edit, and runs `react` with the row's `conflict_found` event, whose `paths` hold `src/beta.txt`
- **THEN** it gives an `Output` with empty text, the tip of `osq/001-a` is the commit it was, and every file under the change folder's `.run/` keeps its bytes:

| Edit | `against` |
|---|---|
| none | `osq/000-other` |
| `main`'s last commit is left out, so nothing conflicts | `main` |
| the worktree's `.run/regressed/change.md` holds `---\nreason: verify_red\n---\nred\n` | `main` |
| the checkout's `osq.toml` is rewritten, without a commit, to hold `[vcs]` and `enabled = false` | `main` |

#### Scenario: Checkout changes are passed over
- **WHEN** a test runs `react` with a `conflict_found` event whose `against` is `main`, for the change folder `openspec/changes/001-a` of a scratch project that is no git repository
- **THEN** it gives an `Output` with empty text and writes nothing

#### Scenario: Landed base reopens nothing
- **WHEN** a test builds the repository of "Owned conflicts reopen the owning tasks" with the done tasks 1, 2 and 3 and no file changed on either side, commits `src/beta.txt` with `landed\n` on a branch `osq/000-z` cut from `main`, merges `osq/000-z` into `osq/001-a` with a merge commit, commits `src/beta.txt` with `branch\n` on `osq/001-a`, commits `src/beta.txt` with `landed\n` on `main` under a message ending `Osq-Head: <osq/000-z's tip>`, and runs `react` with a `conflict_found` event whose `against` is `main` and whose `paths` hold `src/beta.txt`
- **THEN** it gives an `Output` with empty text, the tip of `osq/001-a` is the commit it was, and every file under the change folder's `.run/` keeps its bytes
