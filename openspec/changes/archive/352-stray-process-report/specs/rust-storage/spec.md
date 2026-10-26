## ADDED Requirements

### Requirement: Recorded osq pids
`read_recorded_pids(project_root: &Path, home: &Path, folders: &[PathBuf])
-> BTreeSet<u64>` SHALL return every positive pid osq records for a live
run of the project: for each change folder in `folders`, the JSON integer
`pid` of each `.pid` file in `.run/running/` and `.run/locks/`, and the
frontmatter `pid` of `.run/plan-run.md` when its `outcome` is `running`;
and the service and watcher pids `read_watch_state(project_root, home)`
returns. A file that is missing or does not read as described adds
nothing. It does not check whether a pid is alive.

#### Scenario: Recorded pids
- **WHEN** `read_recorded_pids` reads a scratch project whose change folder `001-a` holds `.run/running/1.pid` `{"pid":101,"startedAt":1}`, `.run/locks/2.pid` `{"pid":102}`, `.run/running/3.pid` `not json`, `.run/running/notes.txt` `{"pid":103}` and `.run/plan-run.md` `---\noutcome: running\nchanged: []\nat: 2026-10-26T10:00:00.000Z\npid: 104\n---\n`, whose folder `002-b` holds `.run/running/1.pid` `{"pid":0}` and `.run/plan-run.md` `---\noutcome: ready\nchanged: []\nat: 2026-10-26T10:00:00.000Z\npid: 105\n---\n`, and with a home whose watch state holds no live record
- **THEN** it returns `{101, 102, 104}`
