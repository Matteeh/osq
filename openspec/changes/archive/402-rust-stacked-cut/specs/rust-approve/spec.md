## MODIFIED Requirements

### Requirement: Approve arguments
`ApproveFeature::run` SHALL return `FeatureError::unknown_command` with the
invocation's command for any command but `approve` and `reject`. An
`approve` invocation's arguments `--base-ok`, `--ignore-dirty` and
`--cut` are flags, which may appear anywhere and more than once, and every
other argument is a change id. `--cut` runs "Stacked cut" instead of an
approval, and stays out of the command's usage, since only the loop starts
it. `approve` SHALL return
`FeatureError::usage("approve", "expected one change id, got <n>")` for an
invocation with `n` change ids when `n` is not 1, before it reads any
file. The flags change only what "Approval refusals with git on" refuses.
Every other failure of `approve` SHALL be `FeatureError::failed` with the
command `approve` and the message the other approve requirements name.

#### Scenario: Approve argument errors
- **WHEN** a test runs the invocation in the row with a root that holds no `openspec/` folder
- **THEN** it gives the row's error:

| Invocation | Error |
|---|---|
| `approve` with no args | `Usage` error displayed `usage of approve: expected one change id, got 0` |
| `approve` with args `1`, `2` | `Usage` error displayed `usage of approve: expected one change id, got 2` |
| `queue` with args `1` | `UnknownCommand` error displayed `unknown command: queue` |
| `approve` with args `--base-ok`, `--ignore-dirty` | `Usage` error displayed `usage of approve: expected one change id, got 0` |
| `approve` with args `1`, `--base-ok`, `2` | `Usage` error displayed `usage of approve: expected one change id, got 2` |
| `approve` with args `--ignore-dirty`, `9`, `--base-ok`, `--base-ok` | `Failed` error displayed `approve failed: no change matches "9"; give the change's number, such as 7 or 007, or its full folder name` |

#### Scenario: Cut argument errors
- **WHEN** a test runs `approve` with the row's arguments on a root that holds no `openspec/` folder
- **THEN** it gives the row's error:

| Arguments | Error |
|---|---|
| `--cut` | `Usage` error displayed `usage of approve: expected one change id, got 0` |
| `1`, `--cut`, `2` | `Usage` error displayed `usage of approve: expected one change id, got 2` |

## ADDED Requirements

### Requirement: Stacked cut
`approve <id> --cut` SHALL cut one stacked approval into its branch and
worktree, or halt it, as watcher-and-harness "Stacked cut" and "Stacked
halt" say for one change, so the loop can start it as a scheduled start
(ADR 031). With git off, as "Worktree approval" says, it SHALL fail with
`stacked approvals need vcs.enabled`. Otherwise, with `<repo>` the git
root, `<home>` the process's `HOME`, and every git step through a `GitVcs`
at the root with the config's `timeouts`:

1. The stacked approval is the folder directly under rust-vcs `stacked_root` for the config's `vcs`, `<repo>` and `<home>` whose name the id names, as rust-core `parse_change_id` reads it with `slug` false, and which holds `openspec/changes/<folder>/`. That folder is the stacked copy. With none it SHALL fail with `no stacked approval matches "<id>"`.
2. A stacked copy holding `.run/regressed/change.md` SHALL fail with `<folder> is halted; approve <id> again`, and change nothing.
3. It reads the decision with rust-vcs `read_stack_cut` for the stacked copy, and a git error fails with its display.
4. `Wait` gives the text `<folder> waits for its dependencies` and a newline, and changes nothing.
5. `Halt` writes the halt below with the decision's reason and detail.
6. `Cut` cuts at the decision's base: it creates `osq/<folder>` at the base unless a branch of that name exists; adds a worktree at the path "Worktree approval" gives `<folder>` unless an entry of rust-vcs `worktree_list` has that branch, creating its parent folders and recording `worktree-add` as "Worktree approval" does; runs `vcs.prepare` there, when set, as "Worktree approval" step 2 does; and, unless the branch holds `openspec/changes/<folder>/.run/approved`, replaces the worktree's `openspec/changes/<folder>/` with a copy of the stacked copy, writes its `.run/base` with the worktree's HEAD commit and a newline, and commits that folder with the subject `osq: <id> approved` and the author `vcs.author`. Last, it removes `<stacked_root>/<folder>/`. Its text is `stacked <folder> on <base>: worktree <path>` and a newline.
7. A step of the cut that fails, a missing `vcs.author` included as `vcs.author is required when vcs.enabled is true`, writes the halt below with `stack_cut_failed` and the error's message or display, and keeps the branch, the worktree and the stacked approval, so the next cut reuses the branch and worktree that exist.

A halt SHALL write the stacked copy's `.run/regressed/change.md` as
`---\nreason: <reason>\n---\n<detail>\n` and append one `regressed` event to
its `.run/events/change.jsonl` with the `task` `change`, the `reason` and
the `output` `<detail>`, as rust-run "Worktree halt" records one, and then
fail with `spec <id> halted (<reason>)`.

#### Scenario: Cut onto an archived dependency
- **WHEN** a test builds a scratch git repository on `main` whose `osq.toml` turns git on with an `author` and a scratch `worktreeRoot`, approves `001-a` into its worktree and `002-b`, whose `depends_on` names `001`, as a stacked approval with `approve`, commits the move of `001-a` to `openspec/changes/archive/001-a/` on `osq/001-a`, and runs `approve` with `2` and `--cut`
- **THEN** its text is `stacked 002-b on osq/001-a: worktree <path>` and a newline, the first commit of `osq/002-b` after `osq/001-a`'s tip has the subject `osq: 002 approved` and that tip as its parent, the worktree's `openspec/changes/002-b/.run/base` holds that tip's commit and a newline, `.run/approved` there holds the hash the stacked copy held, and `<stacked_root>/002-b/` is gone

#### Scenario: Cut decisions on disk
- **WHEN** a test builds the repository of "Cut onto an archived dependency" up to the stacked approval of `002-b`, changes it as the row says, and runs `approve` with `2` and `--cut`
- **THEN** it gives the row's result:

| Change | Result |
|---|---|
| none | text `002-b waits for its dependencies` and a newline; no branch `osq/002-b`, the stacked approval unchanged |
| `002-b`'s stacked copy loses `.run/stacked-on` | text `002-b waits for its dependencies` and a newline; no branch `osq/002-b` |
| `001-a` is archived on its branch and that branch is merged into `main` | text `stacked 002-b on main: worktree <path>`; `osq/002-b`'s approved commit has `main`'s tip as its parent |
| `001-a` is moved to `openspec/changes/rejected/001-a/` on its branch | fails with `spec 002 halted (dependency_changed)`; the stacked copy's marker starts `---\nreason: dependency_changed\n---\n` and holds `001-a was rejected or is no longer approved; approve 002 again`; no branch `osq/002-b` |
| `002-b`'s stacked copy holds `.run/regressed/change.md` | fails with `002-b is halted; approve 2 again`, and changes nothing |

#### Scenario: Cut fails and resumes
- **WHEN** a test builds the repository of "Cut onto an archived dependency" with `prepare = "exit 3"` under `[vcs]` written after `002-b` was stacked, runs `approve` with `2` and `--cut`, then sets `prepare` to `true`, removes the stacked copy's `.run/regressed/change.md`, and runs it again
- **THEN** the first run fails with `spec 002 halted (stack_cut_failed)`, keeps the branch `osq/002-b`, its worktree and the stacked approval, and appends a `regressed` event with the reason `stack_cut_failed`; the second run succeeds, and `osq/002-b` holds exactly one commit with the subject `osq: 002 approved`, and no stacked approval of `002-b` remains

#### Scenario: Cut with git off
- **WHEN** a test runs `approve` with `2` and `--cut` on a copy of the approve fixture that is no git repository
- **THEN** it fails with `stacked approvals need vcs.enabled`
