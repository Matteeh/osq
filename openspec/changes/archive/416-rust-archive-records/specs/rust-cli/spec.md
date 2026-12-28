## ADDED Requirements

### Requirement: Archive records through the loop
With `features()` in the loop and git on, a change whose tasks are done SHALL
end up archived in one commit on its branch that holds the `archived` event and
none of osq's bookkeeping, also when a change committed that bookkeeping
before, and also when the archive commit failed and `retry` made it.

#### Scenario: Archive commit without bookkeeping
- **WHEN** a scratch repository has git on in `osq.toml` and an osq worktree on `osq/001-a` holding the approved change `001-a` with `land: manual`, verifies of `true`, its one task's marker and its `done` event, all committed, and the row's step runs
- **THEN** the change is archived in the worktree, the tip of `osq/001-a` holds no path that contains `/delivery.lock`, `/delivered/`, `/.gitignore` or `.tmp`, the tip's `openspec/changes/archive/001-a/.run/events/change.jsonl` holds exactly one `archived` event, and `git status --porcelain` in the worktree is empty:

| Case | Also committed in the change folder | Step |
|---|---|---|
| fresh | nothing | two passes of a `Loop` with `features()`, each followed by `wait_lanes` |
| committed before | `.run/delivery.lock` holding a command's record, `.run/delivered/archive` holding `{}\n` and `.run/delivered/.approve.tmp` holding `{}\n` | the same two passes |
| retried | nothing | `run_cli` with `archive`, `1` while a `pre-commit` hook exits 1, which gives code 1, then the hook removed and `run_cli` with `retry`, `1`, `change`, which gives code 0 |

## MODIFIED Requirements

### Requirement: Steered approval through the CLI
`run_cli` with `approve <id>` on a change rust-approve "Steered approval"
approves SHALL leave the change folder as TypeScript's `osq approve` leaves
it: approve seals the revised plan and appends its `approved` event, and
`run_command` then delivers that event to rust-retry "Approval reaction",
which clears the triggers before `run_cli` returns. Its stdout SHALL be
approve's output, its stderr empty and its code 0.

#### Scenario: Steered approvals equal TypeScript's
- **WHEN** `run_cli` runs with the registry's features and the arguments `approve`, `1` in `<root>/repo` of a scratch repository built as `golden/print-steered-goldens.mjs.txt` builds the row's case from the fixture `tests/fixtures/steered-repo`, a copy of rust-approve's `approve-repo`, with an `osq.toml` that git ignores, whose `[vcs]` table sets `enabled` as the case says, `author = "Osq Bot <bot@example.com>"` and `worktreeRoot` to `<root>/worktrees`, and then runs again with the argument `status` after the change folder's `.run/delivered/` is removed
- **THEN** the first run gives code 0, empty stderr, and stdout equal to the approval lines of `tests/fixtures/steered-golden/<case>.txt`, each followed by a newline; its commit and record sections and its `.run/` tree, written as the script writes them, equal the golden's, leaving out of the tree `.run/.gitignore`, `.run/delivery.lock`, every file under `.run/delivered/`, every `approved` event line, and an event file left with no line; and after the second run every file under the change folder's `.run/` other than `.run/delivered/` keeps the bytes the first run left:

| Case | Git |
|---|---|
| `dead-001` | on |
| `blocked-001` | on |
| `change-001` | on |
| `git-off-001` | off |

### Requirement: Default-branch approval through the CLI
`run_cli` with `approve <id>` on a change with a default-branch trigger
SHALL leave the change as TypeScript's `osq approve` leaves it past any
trigger other than `conflict`: approve merges the default branch inline as
rust-approve "Default-branch approval" says, or approves in place with git
off as rust-approve "Steered approval" says, and `run_command` then
delivers its `approved` event to rust-retry "Approval reaction", which
clears the triggers before `run_cli` returns. A conflict reopens the tasks
rust-approve "Conflict reopen" names and the reaction clears the change's
trigger; an approval stop keeps it. Its stdout SHALL be approve's output,
its stderr empty and its code 0, or, for a stop, its stdout empty, its
stderr the `Failed` error's display and a newline, and its code 1.

#### Scenario: Default-branch approvals equal TypeScript's
- **WHEN** `run_cli` runs with the registry's features and the arguments `approve`, `1` in `<root>/repo` of a scratch repository built as `golden/print-default-branch-goldens.mjs.txt` builds the row's case from the fixture `tests/fixtures/steered-repo`, with an `osq.toml` that git ignores, whose `[vcs]` table sets `enabled` as the case says, `author = "Osq Bot <bot@example.com>"` and `worktreeRoot` to `<root>/worktrees`
- **THEN** it gives code 0, empty stderr, and stdout equal to the approval lines of `tests/fixtures/default-branch-golden/<case>.txt`, each followed by a newline; and its `commits:`, `branches:` and `record:` lines and its `tree:` of the change folder's `.run/`, written as the script writes them, equal the golden's, leaving out of the tree `.run/.gitignore`, `.run/delivery.lock`, every file under `.run/delivered/`, every `approved` event line, and an event file left with no line, with the `synced` line's `duration` any number:

| Case | Git |
|---|---|
| `merge-001` | on |
| `merge-noedit-001` | on |
| `requirement-001` | on |
| `git-off-001` | off |

#### Scenario: Conflicts through the CLI
- **WHEN** `run_cli` runs with the registry's features and the arguments `approve`, `1` on a repository built as rust-approve "Conflicts reopen the owning tasks" builds the row's case from `tests/fixtures/steered-repo`, with done tasks 1, 2 and 3
- **THEN** it gives the row's code, and the change folder's `.run/` holds the row's files:

| Conflicted file | Code | Files |
|---|---|---|
| `src/beta.js` | 0, stdout ending `  Reopened tasks 2 and 3 (src/beta.js conflicted); kept task 1\n  Continues from task 2\n` | `regressed/change.1.md` with `reason: sync_conflict`, no `regressed/change.md`, `events/change.jsonl` ending with a `retry` line for `change` with attempt 2, `done/1`, `done/2.1` and `done/3.1` |
| `src/delta.js` | 1, stdout empty | `regressed/change.md` with `reason: sync_conflict` and the message of rust-approve "Conflicts no task owns stop for planning", no `regressed/change.1.md`, `events/change.jsonl` holding no `retry` line, `done/1`, `done/2` and `done/3` |
