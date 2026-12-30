## ADDED Requirements

### Requirement: Overview commands
`osq status`, `osq inbox`, `osq inbox --json`, the bare `osq` and `osq --json`
SHALL start as many git processes for a project with many landed changes as
for one with few, and a damaged landed change that they do not list SHALL
change nothing in what they print.

The tests run the built binary on a scratch repository with git on, whose
`main` holds the archived changes, each with an `archived` event at the same
time, with `HOME` a fresh empty folder for each run. They count git processes
with `GIT_TRACE2_EVENT` naming an empty folder, in which each git process
writes one file.

#### Scenario: Git processes for two archive sizes
- **WHEN** each of the five commands runs on a repository with 2 landed changes and on one with 12
- **THEN** it starts at least one git process, and the same number on both

#### Scenario: Damaged archived change
- **WHEN** each of the five commands runs on a repository with the landed changes `001-landed` to `012-landed`, before and after `proposal.md` of `012-landed` becomes the bytes `FF FE` and a newline and its `change.jsonl` becomes `not json`
- **THEN** it succeeds and prints the same both times
