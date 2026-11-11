## ADDED Requirements

### Requirement: Worktree rebuild
`rebuild_worktrees(root: &Path, config: &Config, home: &Path) -> Result<Vec<WorktreeRebuild>, PassError>`
in `osq-kernel-loop` SHALL rebuild the worktree of each `osq/` branch whose
folder is missing, as TypeScript's `recreateWorktrees` in
`src/core/vcs/worktree-recreate.ts` does when the watcher starts, as the
housekeeping ADR 031 section 2 names. With the config's `vcs.enabled` off,
or when rust-vcs `project_git_root` gives no root, it SHALL give none and
run no git command. Otherwise, with `<repo>` that root and every git step
through a `GitVcs` at `root` with the config's `timeouts`, it SHALL:

1. read rust-vcs `list_branches` with the prefix `osq/`, and
   `worktree_list`. A worktree entry is gone when its path is not a
   directory. A branch is missing when no worktree entry holds it as its
   branch, or the entry that does is gone. With no missing branch it SHALL
   give none and run no further git command;
2. when an entry is gone, run `worktree_prune` once and record
   `worktree-prune` for the root, as rust-approve "Worktree approval"
   records;
3. for each missing branch in the listed order, with `<folder>` the
   branch's name after `osq/` and `<worktree>` the path approve gives a
   change's worktree, the parent of rust-vcs `stacked_root` for the
   config's `vcs`, `<repo>` and `home`, joined with `<folder>`:
   - read rust-vcs `show` for the branch and
     `openspec/changes/<folder>/.run/approved`. When it gives none, or
     text rust-core `Seal::parse` refuses, the outcome is `NoSeal` and
     nothing is written, so a branch without an approved active change,
     such as an archived one, is never rebuilt;
   - otherwise create `<worktree>`'s parent folders, run `worktree_add`
     with `<worktree>` and the branch, record `worktree-add` for the root,
     and, when `vcs.prepare` is set, run it in `<worktree>` with
     rust-harnesses `run_verify` and the request rust-approve "Worktree
     approval" step 2 gives. The outcome is `Rebuilt`;
   - an error in that step gives the outcome `Failed` holding the error's
     display, or, for a prepare that exits other than 0 or cannot run,
     `prepare failed in worktree <worktree> on branch <branch>:`, a
     newline and its output or the error's display. Nothing is rolled
     back, and the branches after it are still handled.

An error in step 1 or 2 SHALL give `PassError::Vcs`. `WorktreeRebuild` and
`WorktreeOutcome` SHALL be public and derive `Debug`, `Clone`, `PartialEq`
and `Eq`. A `WorktreeRebuild` holds `folder: String`, `path: PathBuf`, the
`<worktree>`, and `outcome: WorktreeOutcome`, one of `Rebuilt`, `NoSeal`
and `Failed(String)`, and displays as:

- `Rebuilt`: `recreated worktree <path> for <folder>`;
- `NoSeal`: `worktree of <folder> not recreated: osq/<folder> holds no approved change`;
- `Failed`: `failed to recreate worktree <path> for <folder>: <message>`.

#### Scenario: Missing worktrees are rebuilt
- **WHEN** a test builds a git repository whose `osq.toml` holds `enabled = true`, an `author` and a `worktreeRoot` naming a scratch folder under `[vcs]`, with worktrees on `osq/001-a` and `osq/002-b` at `<worktreeRoot>/<the repository folder's name>/<folder>`, each with its change folder, `.run/approved` holding a seal included, committed on its branch, makes the row's edit, and runs `rebuild_worktrees`, then runs it again
- **THEN** the first run gives the row's outcomes in branch order, each rebuilt worktree's folder exists at the path it had, has `osq/<folder>` checked out and holds the change's `proposal.md`, `git worktree list` names each worktree once, and the second run gives the row's second result:

| Edit | Outcomes | Second run |
|---|---|---|
| none | none | none |
| remove the folder of `001-a`'s worktree | `001-a` `Rebuilt` | none |
| run `git worktree remove --force` on `001-a`'s worktree | `001-a` `Rebuilt` | none |
| remove the folders of both worktrees | `001-a` `Rebuilt`, `002-b` `Rebuilt` | none |
| remove both folders, and write a regular file at the path of `001-a`'s worktree | `001-a` `Failed` with a message that is not empty, `002-b` `Rebuilt` | `001-a` `Failed` |
| commit `approved` and a line break as `001-a`'s `.run/approved` on its branch, then remove its worktree's folder | `001-a` `NoSeal` | `001-a` `NoSeal` |
| in `001-a`'s worktree, commit the move of its change folder to `openspec/changes/archive/001-a`, then remove the worktree's folder | `001-a` `NoSeal` | `001-a` `NoSeal` |
| create the branch `osq/009-x` at `main` | `009-x` `NoSeal` | `009-x` `NoSeal` |

#### Scenario: Rebuild with git off
- **WHEN** a test runs `rebuild_worktrees` on a root that is no git repository, and on the repository of "Missing worktrees are rebuilt" with the folder of `001-a`'s worktree removed and `enabled = false` under `[vcs]` in `osq.toml`
- **THEN** each gives none, and in the repository the worktree's folder is still missing

#### Scenario: Prepare runs in a rebuilt worktree
- **WHEN** a test runs `rebuild_worktrees` on the repository of "Missing worktrees are rebuilt" with the folder of `001-a`'s worktree removed and the row's `prepare` under `[vcs]` in `osq.toml`
- **THEN** the outcome of `001-a` is the row's, and the worktree's folder exists:

| `prepare` | Outcome |
|---|---|
| `touch prepared.txt` | `Rebuilt`, and the worktree holds `prepared.txt` |
| `echo broken; exit 3` | `Failed` with a message that starts `prepare failed in worktree ` and holds ` on branch osq/001-a:` and `broken` |

#### Scenario: Rebuild lines
- **WHEN** a `WorktreeRebuild` for the folder `001-a` and the path `/w/001-a` is displayed with the row's outcome
- **THEN** it reads the row's text:

| Outcome | Text |
|---|---|
| `Rebuilt` | `recreated worktree /w/001-a for 001-a` |
| `NoSeal` | `worktree of 001-a not recreated: osq/001-a holds no approved change` |
| `Failed` holding `no` | `failed to recreate worktree /w/001-a for 001-a: no` |

## MODIFIED Requirements

### Requirement: Loop pass
`Loop::new(setup: LoopSetup) -> Loop` in `osq-kernel-loop` SHALL build the
loop from a `LoopSetup` holding the project `root`, the `registry` and the
`lane_mode`, and `Loop::pass(&mut self, now_ms: i64) -> Result<PassReport,
PassError>` SHALL run one pass, in ADR 031 section 2's order and nothing
else:

1. Housekeeping: take every `LaneReport` sent since the last pass, end
   those lanes, and append an `Event::LaneFailed` with the message, timestamped
   `now_ms` as rust-loop "Pass conflicts" writes it, to the
   `.run/events/change.jsonl` of each change whose lane failed; read the
   config with rust-config `load_config`; rebuild missing worktrees with
   `rebuild_worktrees`, as rust-loop "Worktree rebuild" says, with the
   process's `HOME`, empty when unset, before any change is read; read the
   changes with `pass_changes`; reap each change in listing order with `reap_change`,
   checking `/proc` with this process's pid, whether the loop has a live
   lane for the change, the config's `timeouts.stale_lock` as `stale` and
   `timeouts.harness_kill_grace` as `grace`, at `now_ms`; and read the
   conflicts with `find_conflicts` at `now_ms`.
2. Holds: `read_holds` at `now_ms`.
3. Schedule: unless the holds hold starts, for each change in listing order
   whose id is in `start` or whose state is `Running`, which has a next
   task and no live lane, leave the change in `busy` when its
   `.run/running/<next task>.pid` exists, so a task another process runs or
   a reaped lock is never started again, unless this pass's `reap_change`
   listed that task in the change's `adoptable`; otherwise try its change
   lock with rust-loop "Change lock" `WhenBusy::Skip` and a `command` holder
   of this process. A `Skipped` lock leaves the change for the next pass and
   never waits; a held lock is dropped at once and a lane starts for the
   change, so the lane's commands take the lock themselves. A change whose
   only waiting task holds a running lock counts that task as its next
   task, and a lane started for an adoptable task is given that task as
   its first (rust-loop "Lanes"), so the run feature adopts it.
4. Deliver: deliver new events for the root as rust-loop "Event delivery"
   says, with the registry's features.

The fifth step, waiting, belongs to the caller. `PassReport` SHALL hold
`steps`, the `PassStep`s run in order, `Housekeeping`, `Holds`, `Schedule`
and `Deliver`; the `holds`; the `conflicts`; `started`, the folders whose
lanes started; `busy`, the folders left for a running lock or a held
change lock; `lanes`, the reports taken in housekeeping; `reaped` and
`stopped`, every change's `ChangeReap` lists joined in listing order;
`worktrees`, the `WorktreeRebuild`s of this pass that are `Rebuilt`, or
whose display differs from the one this `Loop` last reported for the same
folder, so a branch that stays without a worktree is reported once and a
pass with nothing missing reports none; and the delivery `failures` and
`warnings`. `Loop::wait_lanes(&mut self,
timeout: Duration) -> bool` SHALL wait until every live lane has sent its
report, keeping the reports for the next pass, and give whether all did
before `timeout`.

#### Scenario: Pass steps
- **WHEN** a test runs a pass of a `Loop` with registered features on each row's root, then `wait_lanes` with 10 seconds, then a second pass
- **THEN** the first pass's `steps` are `Housekeeping`, `Holds`, `Schedule`, `Deliver`, and its `started`, `busy` and the second pass's `lanes` are the row's:

| Root | Started | Busy | Lanes on the second pass |
|---|---|---|---|
| approved `001-a` with one task, ready | `001-a` | none | `001-a` finished |
| approved `001-a`, and `002-b/.run/paused.md` until an hour after `now_ms` | none | none | none |
| approved `001-a` whose `.run/delivery.lock` the test holds | none | `001-a` | none |
| approved `001-a` with `.run/dead/1.md` | none | none | none |

#### Scenario: Pass records a failed lane
- **WHEN** a test runs a pass on a root with approved `001-a`, whose registered `run` feature panics with `boom`, waits for the lanes and runs a second pass
- **THEN** the second pass's `lanes` hold `001-a` failed, and `001-a/.run/events/change.jsonl` ends with one `lane_failed` line whose `message` holds `boom`

#### Scenario: Pass delivers while held
- **WHEN** a test runs a pass with a feature reacting to `rejected` on a root whose approved `001-a` holds a `rejected` line and whose `002-b/.run/paused.md` holds starts
- **THEN** no lane starts, and the reacting feature is called once for `001-a`

#### Scenario: Pass reaps a crashed lock
- **WHEN** a test runs a pass, with a registered feature reacting to `lock_reaped`, on a root whose approved `001-a` with one task holds `.run/running/1.pid` with a pid that has exited and `startedAt` one minute before `now_ms`
- **THEN** the pass's `reaped` holds `001-a` task `1` as `crashed`, `started` is empty, `busy` holds `001-a`, `001-a/.run/events/1.jsonl` holds one `lock_reaped` line, and the reacting feature is called once for `001-a` in the same pass

#### Scenario: Pass keeps a live lock
- **WHEN** a test runs a pass on a root with `osq.toml` holding `[timeouts]\nstaleLockSeconds = 60`, whose approved `001-a` with one task holds `.run/running/1.pid` with the pid of a program the test runs and `startedAt` `now_ms`
- **THEN** the pass's `reaped` and `stopped` are empty, `started` is empty, `busy` holds `001-a`, and `deadline_ms` is `now_ms` plus 60000

#### Scenario: Pass starts a lane for an adoptable lock
- **WHEN** a test runs a pass, with a registered `run` feature that records its arguments and writes `.run/done/<task>`, on a root whose approved `001-a` with one task holds `.run/running/1.pid` with a pid that has exited and `startedAt` one minute before `now_ms`, with the row's `.run/output/1.jsonl`, then `wait_lanes` with 10 seconds
- **THEN** the pass's `reaped`, `started` and `busy` and the `run` calls are the row's:

| `.run/output/1.jsonl` | Reaped | Started | Busy | `run` calls |
|---|---|---|---|---|
| an empty file | none | `001-a` | none | one, with the change's id and task `1` |
| missing | `001-a` task `1` as `crashed` | none | `001-a` | none |

#### Scenario: Pass rebuilds a missing worktree
- **WHEN** a test builds the repository of "Missing worktrees are rebuilt" with only the worktree on `osq/001-a`, whose approved change has one ready task, and a branch `osq/009-x` at `main` with no worktree, removes the folder of `001-a`'s worktree, and runs a pass with a registered `run` feature that writes `.run/done/<task>`, then `wait_lanes` with 10 seconds, then a second pass
- **THEN** the first pass's `worktrees` hold, in this order, `001-a` as `Rebuilt` at the path the worktree had and `009-x` as `NoSeal`, its `started` holds `001-a`, the worktree's folder exists again and holds `openspec/changes/001-a/.run/done/1`, and the second pass's `worktrees` are empty
