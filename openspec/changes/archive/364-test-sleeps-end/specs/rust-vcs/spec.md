## ADDED Requirements

### Requirement: Git process group
`GitVcs` SHALL start each git command it runs as the leader of a new
process group, and when the command's limit passes SHALL kill that whole
group through the system `kill`, as rust-harnesses "Verify command" stops a
verify, and then wait for git. Every process git started, such as a hook
`core.fsmonitor` names, ends with it, so "Git command"'s timeout leaves no
process behind. A command that ends within its limit is not signalled.

#### Scenario: Timed-out git leaves no child
- **WHEN** a `GitVcs` whose `timeouts.git` is `200ms` runs `status()` on a scratch program that starts `sleep 30` in the background, writes that child's pid to a file and then waits for it
- **THEN** it returns `VcsError::TimedOut`, and within 2 seconds of its return the pid in the file names no running process: `/proc/<pid>` is gone or its state is `Z`
