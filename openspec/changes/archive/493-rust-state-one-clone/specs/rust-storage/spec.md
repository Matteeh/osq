# Spec Delta: rust-storage

## ADDED Requirements

### Requirement: State owner
A database SHALL belong to one clone on a machine, because its id is in
`osq.toml` and so in every clone. The table `owner` holds the folder of that
clone, with links resolved. A git worktree counts as the checkout it belongs to.

`check_state(root)`, which every command and every operation that may write
calls first, SHALL make the clone at `root` the owner when there is none or when
the owner's folder is gone. While another owner is there it SHALL give the error
`this project's state belongs to another clone on this machine: <owner>` and on
the next line `Run osq there. Once that folder is gone, this clone takes over.`

#### Scenario: Two clones of a project
- **WHEN** a test checks a project on a database, then a second clone with the same `osq.toml`, a worktree of the first, and the first by another spelling of its path
- **THEN** only the second is refused, with the text above

#### Scenario: A clone that takes over
- **WHEN** the owner's folder is moved and checked there, a clone appears in the old place, and a new process checks that one
- **THEN** the moved clone passes, and the one in the old place is refused and told where the owner is
