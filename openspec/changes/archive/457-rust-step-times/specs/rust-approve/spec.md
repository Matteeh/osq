# rust-approve

## MODIFIED Requirements

### Requirement: Approval marker
When every check passes, `approve` SHALL write `<seal>` and a newline to the
change folder's `.run/approved`, creating `.run/` when it is missing, where
`<seal>` is the seal rust-storage `change_folder_seal` gives for the folder,
as TypeScript's `approveInPlace` and `writeApprovalSeal` write it. It SHALL
write the marker whether or not the change was approved before, as
TypeScript does, and SHALL leave every other file in the change folder as
it is, except the change stream "Approval time" appends to. A `StorageError` from the seal SHALL fail with its display. It SHALL
then return as its output `Approved <id> (<folder>)`, a newline,
`  Hash: <seal>` and a newline, where `<id>` is the folder's leading
digits, or its whole name when it has none.

#### Scenario: Approval markers
- **WHEN** `approve` runs with the query `1` on a root whose one active change folder `001-a` is a valid change folder, with the row's files
- **THEN** it gives the output `Approved 001 (001-a)\n  Hash: <seal>\n`, written with `\n` escapes, its `.run/approved` holds `<seal>` and a newline, where `<seal>` is the seal `change_folder_seal` gives for `001-a` after the run, and every other row file but `.run/events/change.jsonl` keeps its bytes:

| Files |
|---|
| none, and no `.run/` folder |
| `.run/approved` holding `sha256:` and 64 `0`, `.run/done/1` and `.run/events/1.jsonl` holding one `started` event |
| `.run/approved` holding the folder's current seal and a newline |
| `plan-prompt.md` and `notes/why.md` |

#### Scenario: Output for a folder without a number
- **WHEN** `approve` runs with the query `x-y` on a root whose one active change folder `x-y` is a valid change folder
- **THEN** the output is `Approved x-y (x-y)\n  Hash: <seal>\n`, written with `\n` escapes, where `<seal>` is the seal `change_folder_seal` gives for `x-y`

### Requirement: Worktree approval
`approve` SHALL read `osq.toml` with rust-config `load_config` after it
checks its arguments and before it reads any change, failing with the
`ConfigError`'s display when it cannot. Right after it, `approve` SHALL
call rust-vcs `project_git_root` on the root and fail with the `NestedRoot`'s
display when it gives one, as rust-vcs "Project root check" says. Git is on
when `project_git_root` gives a folder. With git on, once every check the other approve
requirements name has passed, and when "Stacked approval" finds nothing the
change waits for, `approve` SHALL approve the change into its
own branch and worktree as TypeScript's `approveIntoNewWorktree` in
`src/core/spec/approve-worktree.ts` does, instead of writing the
checkout's marker as "Approval marker" says. With git off, including when
git cannot start, it SHALL approve in the checkout as "Approval marker"
says, as TypeScript does when `selectVcs` gives no git.

Here `<seal>` is the seal rust-storage `change_folder_seal` gives for the
checkout's change folder; `<repo>` is the folder `project_git_root` gives;
`<worktree>` is the parent of rust-vcs `stacked_root` for `vcs`, `<repo>`
and the `HOME` variable, empty when unset, joined with `<folder>`;
`<branch>` is `osq/<folder>`; `<base>` is HEAD's commit from rust-vcs
`head`; and "record `<op>` for `<path>`" means rust-vcs
`append_tree_record` to the path rust-vcs `tree_record_path` gives for the
root, read once before the first write, with the time now as
`YYYY-MM-DDTHH:MM:SS.mmmZ` in UTC, `<op>` and `<path>`, and nothing when
that path is none, as TypeScript's `RecordingGitVcs` records. With git on,
`approve` SHALL, in this order:

1. create `<worktree>`'s parent folders, create `<branch>` at `<base>`, or
   at `HEAD` when HEAD has no commit, add the worktree `<worktree>` for
   `<branch>`, and record `worktree-add` for the root, as the invocation
   gives it;
2. when `vcs.prepare` is set, run it in `<worktree>` with rust-harnesses
   `run_verify`, with the process's variables as its source, no configured
   or agent names, no change, diff or extra variables, the config's
   `timeouts.verify_timeout` as its timeout and its
   `timeouts.harness_kill_grace` as its grace. On an exit other than 0, or
   a `ProcessError`, it SHALL roll back and then fail with
   `prepare failed in worktree <worktree> on branch <branch>:`, a newline
   and the output or the error's display, as TypeScript's `runPrepare`
   words it. Unlike TypeScript, which leaves the branch and worktree in
   place, the rollback removes the folder `<worktree>`, runs rust-vcs
   `worktree_prune` in the root, records `worktree-prune` for the root, and
   deletes `<branch>` with rust-vcs `delete_branch`, so a second `approve`
   needs no cleanup. The branch then still points at `<base>` and holds no
   commit of its own, because the approval commit comes after prepare, and
   `delete_branch` refuses any branch HEAD does not hold (ADR 003). When a
   rollback step fails, the rollback stops and the message gains a newline
   and `rollback failed: ` with that error's display;
3. replace `<worktree>/openspec/changes/<folder>` with a copy of the
   checkout's change folder, `.run/` included, and append the event of
   "Approval time" to the copy;
4. write `<seal>` and a newline to the copy's `.run/approved`, `<base>`,
   empty without one, and a newline to `.run/base`, and `<name> <<email>>`
   and a newline to `.run/approver`, where `<name>` and `<email>` are
   rust-vcs `config_value` of `user.name` and `user.email` in the root,
   each empty when unset;
5. commit `openspec/changes/<folder>` with a `GitVcs` in `<worktree>`, the
   message `osq: <id> approved` and the author `vcs.author`, and record
   `commit` for `<worktree>`;
6. remove the folder `<folder>` under rust-vcs `stacked_root` when it
   exists;
7. remove the checkout's change folder, unless rust-vcs `path_exists` says
   `HEAD` holds `openspec/changes/<folder>`.

A `VcsError` or a file error SHALL fail with its display. `approve` SHALL
then return as its output `Approved <id> (<folder>)`, `  Hash: <seal>`,
the line "Rejected branch claim" adds when it renamed a branch,
`  Worktree: <worktree>` and `  Branch: <branch>`, each followed by a
newline, where `<id>` is as "Approval marker" says. Unlike TypeScript, it
writes no `.run/manifest.json` and no `.run/plan.jsonl`, prints no digest
lines, and runs prepare with the verify role's environment.

#### Scenario: Worktree approvals equal TypeScript's
- **WHEN** `approve` runs with the row's query on a scratch git repository `<root>/repo` built as `golden/print-goldens.mjs.txt` builds it: a copy of `tests/fixtures/approve-repo` on the branch `main`, whose one commit holds every file but the folder `openspec/changes/001-alpha-twice`, with the git settings `user.name` `Osq Tester` and `user.email` `tester@example.com`, and an `osq.toml` that git ignores, whose `[vcs]` table sets `enabled = true`, `author = "Osq Bot <bot@example.com>"`, `worktreeRoot` to `<root>/worktrees` and the row's settings
- **THEN** its outcome, its approval lines or its message, the `osq/` branches, the osq worktrees, whether the checkout's copy exists, the approval commit, the lines of `<root>/repo/.git/osq-trees.jsonl` with each `at` written as `<at>`, and the worktree copy's `.run/` files, written as the script writes them, with `.run/events/change.jsonl` left out everywhere, equal `tests/fixtures/approve-worktree/<golden>`, which TypeScript's built `dist` printed for the same repository:

| Golden | Query | Settings |
|---|---|---|
| `draft-001.txt` | `1` | none |
| `committed-002.txt` | `2` | none |
| `prepare-passes-001.txt` | `1` | `prepare = "echo prepared > prepared.txt"` |

#### Scenario: Prepare failure rolls back
- **WHEN** `approve` runs with the query `1` on a repository built as "Worktree approvals equal TypeScript's" builds it with the setting `prepare = "echo prepare said no; exit 3"`, and then, after `osq.toml`'s `prepare` is changed to `echo prepared > prepared.txt`, runs with the query `1` again
- **THEN** the first run gives a `Failed` error whose message, trailing whitespace dropped, is the message of `tests/fixtures/approve-worktree/prepare-fails-001.txt`, `prepare failed in worktree <root>/worktrees/repo/001-alpha-twice on branch osq/001-alpha-twice:\nprepare said no`, written with `\n` escapes; after it there is no `osq/` branch, no osq worktree and no folder `<root>/worktrees/repo/001-alpha-twice`, the checkout's copy exists, and the tree record's lines are `{"at":"<at>","op":"worktree-add","root":"<root>/repo"}` and `{"at":"<at>","op":"worktree-prune","root":"<root>/repo"}`, where TypeScript's golden keeps the branch and the worktree; the second run gives an `Output`, and its golden text equals `prepare-passes-001.txt` except that its record section starts with those two lines

#### Scenario: Git off approves in the checkout
- **WHEN** `approve` runs with the query `1` on a scratch copy of `tests/fixtures/approve-repo` under `CARGO_TARGET_TMPDIR`, which sits inside this repository's git work tree but is not its top level, with an `osq.toml` whose `[vcs]` table sets `enabled = false` and `author = "Osq Bot <bot@example.com>"`
- **THEN** it gives the output `Approved 001 (001-alpha-twice)\n  Hash: sha256:9aee5f041660ed83152089fd3d7880dd5fb428427af3e27e1aa995cd95b34ad1\n`, written with `\n` escapes, and the copy's `openspec/changes/001-alpha-twice/.run/approved` holds that seal and a newline

#### Scenario: Stacked copy removed
- **WHEN** `approve` runs with the query `1` on the repository of the row `draft-001.txt` of "Worktree approvals equal TypeScript's", which also holds the file `<root>/worktrees/repo/.stacked/001-alpha-twice/note.txt`
- **THEN** it gives an `Output`, and the folder `<root>/worktrees/repo/.stacked/001-alpha-twice` no longer exists

#### Scenario: Unreadable config
- **WHEN** `approve` runs with the query `1` on a scratch copy of `tests/fixtures/approve-repo` whose `osq.toml` holds a `[vcs]` table with `enabled = "yes"`
- **THEN** it gives a `Failed` error displayed `approve failed: vcs.enabled must be a boolean`, and the copy's `openspec/changes/001-alpha-twice/.run/` does not exist

### Requirement: Stacked approval
With git on, as "Worktree approval" says, once the refusals "Approval
refusals with git on" names have passed and "Rejected branch claim" has
renamed any rejected branch, `approve` SHALL work out what the change waits
for with rust-vcs "Awaited for approval", over rust-storage
`list_tree_changes` of `change_trees` for the root, the worktrees rust-vcs
`worktree_list` gives and the folders directly under rust-vcs `stacked_root`,
with the `HOME` variable as the home folder. When that is not empty, it SHALL
record a stacked approval as TypeScript's `recordStackedApproval` in
`src/core/spec/stack-dependencies.ts` does, in place of the branch and worktree
"Worktree approval" makes.

With `<stacked>` the folder `<folder>` under `stacked_root` for `vcs`, the
folder `project_git_root` gives and the `HOME` variable, empty when unset,
and `<seal>` as "Worktree approval" says, a stacked approval SHALL, in this
order:

1. remove `<stacked>` when it exists;
2. copy the checkout's change folder, `.run/` included, to
   `<stacked>/openspec/changes/<folder>`, and append the event of "Approval
   time" to the copy;
3. write `<seal>` and a newline to the copy's `.run/approved`, creating
   `.run/` when needed, and `.run/approver` as "Worktree approval" writes
   it;
4. write the copy's `.run/stacked-on`: one line per entry of what the
   change waits for, in order, `<folder> <hash>` for a declared entry and
   `<folder> <hash> overlap <capabilities>` for an overlap entry, with the
   capabilities joined by `,`, the lines joined by a newline, with none
   after the last;
5. remove the checkout's change folder, unless rust-vcs `path_exists` says
   `HEAD` holds `openspec/changes/<folder>`.

A stacked approval makes no branch, worktree or commit, adds no line to the
tree record, and writes no `.run/base`. A `VcsError` or a file
error SHALL fail with its display. `approve` SHALL then return as its output
`Approved <id> (<folder>)`, `  Hash: <seal>`, the line "Rejected branch
claim" adds when it renamed a branch, `  Waiting for: <folders>` with the
folders of what the change waits for joined by `, `, one
`  Runs after <f>, which also writes <capabilities>` per overlap entry, in
order, with its capabilities joined by `, `, and `  Stacked: <stacked>`,
each followed by a newline. As in "Worktree approval", it writes no
`.run/manifest.json` and no `.run/plan.jsonl` and prints no digest lines.

#### Scenario: Stacked approvals equal TypeScript's
- **WHEN** `approve` runs with each query of the row's steps in turn on a repository built as "Worktree approvals equal TypeScript's" builds it, with no settings, after the row's setup, where `003-alpha-thrice` and `004-alpha-four` are uncommitted copies of the folder `001-alpha-twice` under those names, made before the first run
- **THEN** the last run's outcome and approval lines, the `osq/` branches, the osq worktrees, whether the queried folder's checkout copy exists, the lines of `<root>/repo/.git/osq-trees.jsonl` with each `at` written as `<at>`, every file under `<root>/worktrees/repo/.stacked/<folder>` and the stacked copy's `.run/` files, `.run/events/change.jsonl` left out, written as `golden/print-stacked-goldens.mjs.txt` writes them, equal `tests/fixtures/stacked-golden/<golden>`, which TypeScript's built `dist` printed for the same repository:

| Golden | Steps | Setup |
|---|---|---|
| `overlap-003.txt` | `1`, `3` | `003-alpha-thrice` exists |
| `chain-004.txt` | `1`, `3`, `4` | `003-alpha-thrice` and `004-alpha-four` exist |
| `declared-002.txt` | `1`, `2` | `002-gamma`'s proposal says `depends_on: ["001"]` |
| `kept-003.txt` | `1`, `3` | `003-alpha-thrice` exists; a branch `osq/003-alpha-thrice` whose one commit past `main` adds `openspec/changes/rejected/003-alpha-thrice/.run/rejected.md` |

#### Scenario: What a stacked approval waits for
- **WHEN** `approve` runs with the row's query on a repository built as "Worktree approvals equal TypeScript's" builds it, with no settings, after the row's setup, where `003-alpha-thrice` is a copy of the folder `001-alpha-twice` under that name, not committed, `<seal>` is `sha256:9aee5f041660ed83152089fd3d7880dd5fb428427af3e27e1aa995cd95b34ad1`, and "sealed" is a `.run/approved` holding `sealed` and a newline
- **THEN** it gives an `Output`, and `<root>/worktrees/repo/.stacked/<folder>/openspec/changes/<folder>/.run/stacked-on` for the queried folder holds the row's lines, joined by a newline with none after the last, or, where the row says not stacked, it creates the branch `osq/<folder>` and no folder `<root>/worktrees/repo/.stacked/<folder>`:

| Setup | Query | Result |
|---|---|---|
| `approve` ran with `1`; `002-gamma`'s proposal says `depends_on: ["001"]` | `2` | `001-alpha-twice <seal>` |
| `002-gamma`'s proposal says `depends_on: ["001"]` | `2` | not stacked |
| `003-alpha-thrice` exists and `approve` ran with `3` | `1` | `003-alpha-thrice <seal> overlap alpha` |
| `approve` ran with `2` | `1` | not stacked |
| `<root>/worktrees/repo/.stacked/003-alpha-thrice/openspec/changes/003-alpha-thrice` is a copy of `001-alpha-twice` that is sealed | `1` | `003-alpha-thrice sealed overlap alpha` |
| `002-gamma`'s proposal says `depends_on: ["001"]`; a branch `osq/001-alpha-twice` whose one commit past `main` adds `openspec/changes/archive/001-alpha-twice/.run/approved`, sealed | `2` | `001-alpha-twice sealed` |
| `003-alpha-thrice` exists and `approve` ran with `3`; `001-alpha-twice`'s proposal says `depends_on: ["003"]` | `1` | `003-alpha-thrice <seal>` |
| `002-gamma`'s proposal says `depends_on: ["001"]`; `main` gains a commit that adds `openspec/changes/archive/001-alpha-twice/` as a copy of `001-alpha-twice` that is sealed | `2` | not stacked |
| `approve` ran with `2`; `001-alpha-twice/.run/stacked-on` in the checkout holds `002-gamma sha256:old overlap gamma,,beta` and a newline, then `junk`, then `001-alpha-twice x` | `1` | `002-gamma sha256:old overlap gamma,beta` |
| `approve` ran with `2`; `001-alpha-twice/.run/stacked-on` in the checkout holds `003-alpha-thrice sha256:old overlap alpha` | `1` | not stacked |

#### Scenario: Stacked folder replaced
- **WHEN** `approve` runs with the query `1` and then `3` on a repository built as the row `overlap-003.txt` of "Stacked approvals equal TypeScript's" builds it, which also holds the file `<root>/worktrees/repo/.stacked/003-alpha-thrice/note.txt`, written before the first run
- **THEN** the second run gives an `Output`, and the folder `<root>/worktrees/repo/.stacked/003-alpha-thrice` holds no `note.txt`

#### Scenario: Changes that already wait for the approved one
- **WHEN** `approve` runs with the query `1` on a repository built as "What a stacked approval waits for" builds it, after the row's setup, where "stacked `<f>`" is a sealed folder `<root>/worktrees/repo/.stacked/<f>/openspec/changes/<f>`, a copy of `002-gamma` for that name and of `001-alpha-twice` for any other, with the `depends_on` and `.run/stacked-on` the row gives
- **THEN** it gives the row's result, as "What a stacked approval waits for" checks it:

| Setup | Result |
|---|---|
| stacked `003-alpha-thrice` whose lines are `001-alpha-twice x overlap alpha` | not stacked |
| stacked `002-gamma` with `depends_on: ["001"]`; stacked `003-alpha-thrice` with `depends_on: ["002"]` | not stacked |
| the setup of the row above; `001-alpha-twice/.run/stacked-on` in the checkout holds `003-alpha-thrice sha256:old overlap alpha` | not stacked |
| stacked `003-alpha-thrice`; stacked `004-alpha-four` whose lines are `003-alpha-thrice sealed overlap alpha`, then `001-alpha-twice x overlap alpha` | `003-alpha-thrice sealed overlap alpha` |
| stacked `003-alpha-thrice` with `depends_on: ["001"]`; `001-alpha-twice`'s proposal says `depends_on: ["003"]` | `003-alpha-thrice sealed` |
| the checkout's `002-gamma` has `depends_on: ["001"]` and no `.run/approved`; stacked `003-alpha-thrice` with `depends_on: ["002"]` | `003-alpha-thrice sealed overlap alpha` |

### Requirement: Steering refusal
Before it validates or writes anything, `approve` SHALL read the change with
rust-storage `read_change`, failing with the `StorageError`'s display when
it cannot. An approved change, one whose snapshot is `approved`, has the
steering triggers TypeScript's `deriveSteering` in
`src/core/status/steering.ts` gives from the same marker facts, each a
target, a kind and a reason, shown as `<target> <kind> (<reason>)`, where
`<target>` is `change` or `task <n>`:

- The change's trigger comes from `change_regressed`: the reason
  `sync_conflict` gives the kind `conflict`, `requirement_changed` gives
  `requirement_changed`, and `verify_red`, `verify_path_missing` and
  `sync_verify_red` give `regression`; any other reason gives none.
- Then each task in task order: a regressed marker gives the kind
  `regression` with its reason, except one with the reason
  `scope_regression` whose `verification_passed` is true, which gives none;
  otherwise a done task gives none; otherwise a dead marker with the reason
  `blocked` or `entry_missing` gives `blocked`, one whose `stuck` is true
  gives `stuck`, and any other gives none.

An unapproved change has no steering trigger. The triggers `approve` acts on
are, for a change in an osq worktree, a tree whose `folder` is not none, its
steering triggers, or, with none, one trigger of the kind `dead` for each
task, in task order, that has a dead marker and no done or regressed marker,
with the dead marker's reason, as TypeScript's `humanSteering` gives them;
for a change in the root's own tree, its steering triggers. A trigger is a
default-branch trigger when its kind is `conflict` or `requirement_changed`,
or it is a `regression` with the reason `sync_verify_red`, as TypeScript's
`isDefaultBranchTrigger` says.

For a change with triggers, `approve` SHALL refuse, in this order and
writing nothing:

- a task whose `.run/running/<n>.pid` exists and that has no regressed, done
  or dead marker, with `<folder> has a task running; approve it after the task ends`,
  as TypeScript's `approveSteeredChange` refuses it; unlike TypeScript, Rust
  refuses it in the checkout too;
- an archived change with no default-branch trigger, with
  `Change <folder> needs steering: <triggers>. Rust approve steers an archived change only past a default-branch trigger.`;
- with git on, a change in the root's own tree, with
  `Change <folder> needs steering: <triggers>. Rust approve steers a change with git on only in its worktree.`,

where `<triggers>` are every trigger shown, joined by `, `. A change in an
osq worktree with a default-branch trigger is approved as "Default-branch
approval" says. Every other change with triggers, a change with git off
and a default-branch trigger included, is approved as "Steered approval"
says. A change in an osq worktree with no triggers goes on to the checks
the other approve requirements name.

#### Scenario: Steering triggers
- **WHEN** `approve` runs with the query `1`, with git off, on a root whose one active change folder `001-a` is a valid change folder holding `tasks/1.md` and `tasks/2.md`, with the row's files under `.run/`, each marker's frontmatter written as the row gives it, calling the feature's `run`, so no event is delivered
- **THEN** it gives the row's `Failed` message and every file under `.run/` keeps its bytes; or, where the row says approved, it gives the `Output` `Approved 001 (001-a)\n  Hash: <seal>\n`, `.run/approved` holds the folder's seal and a newline, and no `.run/events/change.jsonl` is written; or, where the row says first, it does the same but `.run/events/change.jsonl` holds one `approved` line with no target; or, where the row says steered, it gives that `Output` followed by `  Continues from task <n>\n` for the row's task, `.run/approved` holds the seal and a newline, `.run/events/change.jsonl` holds one `approved` line whose `hash` is the seal and whose `targets` are the row's, and every other file under `.run/` keeps its bytes:

| Files under `.run/` | Result |
|---|---|
| `approved`, `regressed/change.md` with `reason: sync_conflict` | steered, targets `change`, task 1 |
| `approved`, `regressed/change.md` with `reason: requirement_changed` | steered, targets `change`, task 1 |
| `approved`, `regressed/change.md` with `reason: sync_verify_red` | steered, targets `change`, task 1 |
| `approved`, `regressed/change.md` with `reason: verify_path_missing` | steered, targets `change`, task 1 |
| `approved`, `regressed/change.md` with `reason: worktree_dirty` | approved |
| `approved`, `regressed/1.md` with `reason: scope_regression` | steered, targets `1`, task 1 |
| `approved`, `regressed/1.md` with `reason: scope_regression` and `verification_passed: true` | approved |
| `approved`, `dead/1.md` with `reason: blocked` | steered, targets `1`, task 1 |
| `approved`, `dead/1.md` with `reason: entry_missing` | steered, targets `1`, task 1 |
| `approved`, `dead/1.md` with `reason: verify_red` and `stuck: true` | steered, targets `1`, task 1 |
| `approved`, `dead/1.md` with `reason: verify_red` | approved |
| `approved`, `done/1` and `dead/1.md` with `reason: blocked` | approved |
| `dead/1.md` with `reason: blocked`, no `approved` | first |
| `approved`, `regressed/change.md` with `reason: verify_red`, `dead/2.md` with `reason: blocked` | steered, targets `change` and `2`, task 1 |
| `approved`, `done/1`, `regressed/change.md` with `reason: verify_red` | steered, targets `change`, task 2 |
| `approved`, `regressed/change.md` with `reason: verify_red`, `running/2.pid` holding `{"pid":999999,"startedAt":0}` | `001-a has a task running; approve it after the task ends` |
| `approved`, `regressed/change.md` with `reason: sync_conflict`, `running/1.pid` holding `{"pid":999999,"startedAt":0}` | `001-a has a task running; approve it after the task ends` |

## ADDED Requirements

### Requirement: Approval time
The first time `approve` seals a plan, it SHALL append one rust-core
`approved` event line to the `.run/events/change.jsonl` of the sealed copy,
before it writes `.run/approved`, creating the folders it needs: in the
checkout with git off, in the worktree's copy with git on, so the approval
commit holds it, and in the stacked copy when the change waits for another.
Its time is now, as `YYYY-MM-DDTHH:MM:SS.mmmZ` in UTC, its `hash` is
`<seal>`, its `targets` is empty, and its `planEditedAt` is the newest
modification time of the files in the change folder the person approved,
leaving out `plan-prompt.md` and `.run/` and left out itself without one. The
time from that edit to the event is how long the plan waited for the person.

It is the first time when the folder the person approved has no
`.run/approved`. Any later approval SHALL add no such line, so the first one
stays with the change through the stack, the archive and the land. A line that
cannot be written SHALL fail with the write error's display. TypeScript writes
this time to `.run/manifest.json` instead, and Rust does not write that file.

#### Scenario: First approvals
- **WHEN** `approve` runs with git off, into a worktree and as a stacked approval, each on a plan whose files were edited a day before 2026-09-21T14:13:20.000Z except `tasks/1.md`, edited at that time, and whose `plan-prompt.md` and one file under `.run/` were written after it
- **THEN** the sealed copy's `change.jsonl` holds one line, an `approved` event with the time of the run, the seal as `hash`, no targets and the `planEditedAt` `2026-09-21T14:13:20.000Z`, and the approval commit of the worktree holds that file

#### Scenario: An approval that is not the first
- **WHEN** `approve` runs twice on one change with git off
- **THEN** the change stream is the same after the second run
