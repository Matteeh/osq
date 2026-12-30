## MODIFIED Requirements

### Requirement: Status command
`status` SHALL refuse any argument with
`FeatureError::usage("status", "takes no arguments")` before it reads any
file. It reads the root's `osq.toml` and decides whether git is on as "Show
git state" says, failing as it says. It reads the watch state, the
after-land failure and the autopilot stop only through rust-storage
`read_watch_state`, `read_after_land_failure` and `read_autopilot_stop`,
and the failing validator run only through `validator_failing` over
`read_archived_events`, with the
home taken from the `HOME` environment variable; without `HOME` there is no
watch state, so the watcher line reads not running, and no after-land
failure. With git on, it reads the names of the archived folders on the
default branch with one `Vcs::list_folder`, and an archived change whose folder
is among them has landed: status starts no git process for it and reads no
other file of it. It returns `Output::text` holding the status text followed by one
newline.

#### Scenario: Status argument error
- **WHEN** a test runs `status` with the argument `1` on a root that holds no `openspec/` folder
- **THEN** it gives the `Usage` error displayed as `usage of status: takes no arguments`

#### Scenario: Damaged landed change
- **WHEN** a test runs `status` on a copy of `show-project` with git on, committed to `main`, before and after the `proposal.md` of `010-archived` becomes the bytes `FF FE` and a newline
- **THEN** both runs give the same text, which holds the line `Archived specs: 1`
