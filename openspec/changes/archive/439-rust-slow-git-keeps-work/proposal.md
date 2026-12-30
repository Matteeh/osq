---
title: A slow git command never throws away a finished task
depends_on: []
verify: sh scripts/verify-rust.sh
features:
  reads: []
---
## Goal

On 2026-12-29 the agent of 437's task 1 finished well. Then the run stopped
about 10 seconds later, with no marker and no reason in the log, most likely
because one `git status` passed its 10-second limit. The run let go of the
task, the next pass found the agent's files, and the change halted as
`worktree_dirty`. A person had to throw the work away. After this change osq
keeps such a task and finishes it by itself on a later pass, without starting
the agent again, and the watcher's log says why a run stopped.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with the
corpus tests, and the mutation check on the changed lines.

The code was tried on a throwaway copy of this repository on 2026-12-30: a git
status that was slow once after the agent's exit, and one that was slow before
the commit, both kept the task, and the second run finished it with one agent
start. All 1,864 workspace tests passed; the corpus tests were not run. The
mutation check missed nothing.

## Non-goals

- Raising any limit. That git status now uses `timeouts.gitSeconds`, like every other git call of a run; until now it always had 10 seconds.
- A crash or restart of osq between the agent's exit and the end of the verify. That already works: rust-run "Task adoption" finishes such a task, and its scenario "Run killed during verify is adopted" proves it.
- A commit git refuses or that passes `gitCommitSeconds`. It halts the change with `commit_failed` as today, which keeps the work.
- An error before the agent has exited. Nothing is lost there, and the next pass starts the task again as today.
- Errors of the land, cut and autopilot lanes in the log.
- TypeScript osq.

## Surface

- Changed: the watcher's log has a line `<change> task <n>: <error>` for each run that gave an error, a dead task included.
- Changed: `timeouts.gitSeconds` also limits the git status before and after the agent's run.

## Decisions

- ADR 022: the run feature decides what stays; the loop kernel only reports and spaces the tries.
- ADR 023: unchanged.
- ADR 024: every new test carries its `Covers:` line.
- ADR 025: no format changes and no new event. A kept lock and its output files are today's files, left in place.
- ADR 026: unchanged.
- ADR 027: unchanged.
- ADR 028: unchanged.
- ADR 029: unchanged.
- ADR 030: unchanged.
- ADR 031: a pass keeps its five steps; housekeeping also notes which lanes gave an error.
- ADR 032: section 3's adoption finishes the task, and section 5's stale limit still ends one that never succeeds.
- ADR 033: unchanged.
- ADR 034: unchanged; only the run feature touches its own lock and output files.
- ADR 035: unchanged.

## Assumptions

- The slow git status in 437 is the likely cause, not a proved one. Any other error at that point, without a marker, is handled the same way.
- A task whose end keeps failing is tried once every `watch.pollSeconds`, 30 by default, until `staleLockSeconds` after its start. Then it dies as `timeout`, as a stale lock does today.
- When the agent ran out of time, wrote no result, and git was slow after that too, the task dies as `crashed` and not `timeout`, since adoption reads only the exit code.

## Contract

The deltas below hold the contract.

## Human steps

None
