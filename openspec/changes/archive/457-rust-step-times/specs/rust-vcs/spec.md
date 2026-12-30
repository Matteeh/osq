# rust-vcs

## ADDED Requirements

### Requirement: Land times
`Vcs::trailer_times(branch, key)` SHALL give, for every commit on the branch's
first-parent line whose message has a trailer `key`, the trailer's value and
the commit's committer time in whole seconds since the Unix epoch, newest
commit first, with one git command. It gives nothing for a branch git does not
know, and `VcsError::Spawn` when the git program cannot start. A land commit
carries `Osq-Change: <folder>`, so this says when each change landed.

#### Scenario: Times of landed changes
- **WHEN** a repository's `main` has, in order, a commit with `Osq-Change: 001-a`, one without a trailer, one with `Osq-Change: 002-b` and another trailer, and a merge of a branch whose commit has `Osq-Change: 009-side`, all made at 2000-01-01T00:00:00Z
- **THEN** `trailer_times("main", "Osq-Change")` gives `002-b` and then `001-a`, each with 946684800; for the branch `nope` it gives nothing; and with a git program that does not exist it gives `VcsError::Spawn`
