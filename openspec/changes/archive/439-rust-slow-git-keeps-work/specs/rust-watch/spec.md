## MODIFIED Requirements

### Requirement: Pass lines
`pass_lines(report: &PassReport) -> Vec<String>` in `osq-feature-watch`
SHALL give the log lines of one loop pass, rust-loop `PassReport`, and
nothing for a pass in which nothing happened, in this order:

1. for each of `lanes`: for each of its `errors`, `<folder> task <task>:
   <message>`, then `lane finished: <folder>`, or `lane failed:
   <folder>: <message>`;
2. for each of `reaped`: `reaped lock: <folder> task <task> (<reason>)`,
   with the dead reason's `as_str()`;
3. for each of `stopped`: `stopped stray group <pgid>: <folder> task
   <task>`;
4. for each of `worktrees`: its display;
5. for each of `started`: `started: <folder>`;
6. for each of `failures`: its display;
7. each of `warnings` as it is.

Conflicts, holds and busy changes give no line, since a pass reports them
again every time while they last and the change's events already hold them.

#### Scenario: Lines of a pass
- **WHEN** `pass_lines` reads a `PassReport` whose other fields are empty and which holds the lanes `001-a` finished with the error `run failed: no` of task `1` and `002-b` failed with `boom`, the reaped lock of `003-c` task `2` as `crashed`, the stopped group `4242` of `003-c` task `1`, the rebuilt worktree `/w/007-g` of `007-g`, the started folders `004-d` and `005-e`, the failure of feature `run` for the event `lock_reaped` and the change `003-c` with the message `no`, the warning `w`, one conflict and the busy folder `006-f`
- **THEN** it gives `001-a task 1: run failed: no`, `lane finished: 001-a`, `lane failed: 002-b: boom`, `reaped lock: 003-c task 2 (crashed)`, `stopped stray group 4242: 003-c task 1`, `recreated worktree /w/007-g for 007-g`, `started: 004-d`, `started: 005-e`, `run could not handle lock_reaped for 003-c: no` and `w`, in that order

#### Scenario: Lines of an empty pass
- **WHEN** `pass_lines` reads a `PassReport` that holds only its four steps, a poll and one busy folder
- **THEN** it gives no line
