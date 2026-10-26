## ADDED Requirements

### Requirement: Doctor stray processes
`doctor` SHALL add the `doctor_line()` of rust-harnesses "Stray check
text" as its last line when there is one, from
`stray_check("/proc", rules)`. The rules are `StrayRules::for_project`
with the root, the loaded `vcs.worktreeRoot`, `HOME`, the process's
temporary folder (`TMPDIR` when set and not empty, else `/tmp`), the
rust-storage `read_recorded_pids` of every change folder doctor lists for
its change checks, and `timeouts.staleLockSeconds`. The line is a
warning, so it never makes doctor fail, and doctor never stops a process.
With no stray and `/proc` present, doctor prints nothing new.

#### Scenario: Doctor reports a stray
- **WHEN** a test starts `sleep 8` with its working folder in a new folder under a scratch worktree root, runs `doctor` on a scratch root whose `osq.toml` sets `vcs.worktreeRoot` to that root's absolute path and `timeouts.staleLockSeconds` to 1, two seconds later, and then stops the child
- **THEN** the last line doctor prints starts with `[warn] stray-processes: ` and holds the entry `pid <pid>, 0m, <folder>, sleep 8 (kill <pid>)`, with the child's pid and folder; other strays on the machine may share the line

#### Scenario: Doctor ignores a running task's child
- **WHEN** the same runs, but a change folder `openspec/changes/001-a/.run/running/1.pid` holds `{"pid":<the test process's pid>}`
- **THEN** no line doctor prints names `pid <the child's pid>,`
