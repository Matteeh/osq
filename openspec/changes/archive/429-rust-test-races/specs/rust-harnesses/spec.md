## MODIFIED Requirements

### Requirement: Process group stop
`stop_process_group(proc_root: &Path, record: &ProcessRecord, grace:
Duration) -> GroupStop` in `osq-kernel-harnesses` SHALL stop the process
group a record names, as the runner stops a group on a timeout:

1. When `process_record_alive(proc_root, record)` is false, it sends no
   signal and gives `GroupStop::Gone`.
2. Otherwise it sends `TERM` to the group `record.pgid`, the negative pid,
   as the runner's group signal does, and checks the record every 50
   milliseconds until it is no longer alive or `grace` has passed. A
   process whose `/proc/<pid>/stat` state, field 3, is `Z` counts as
   ended, since only its parent can reap it.
3. When it ended within `grace` it gives `GroupStop::Ended`; otherwise it
   sends `KILL` to the group and gives `GroupStop::Killed`.

`GroupStop` SHALL derive `Clone`, `Copy`, `Debug`, `PartialEq` and `Eq`.
The function signals nothing but the record's group.

#### Scenario: Stopping a recorded group
- **WHEN** a test starts the row's program in its own process group, waits until the program has written `ready`, builds its `ProcessRecord` with its pid as pid and pgid and its start ticks from `/proc/<pid>/stat`, and calls `stop_process_group` with `/proc` and the row's grace
- **THEN** it gives the row's result, and the program has exited within one second after the call returns:

| Program | Grace | Result |
|---|---|---|
| `/bin/sh -c ': > ready; i=0; while [ $i -lt 50 ]; do sleep 0.1; i=$((i+1)); done'` | 2 seconds | `GroupStop::Ended` |
| `/bin/sh -c 'trap "" TERM; : > ready; i=0; while [ $i -lt 50 ]; do sleep 0.1; i=$((i+1)); done'` | 300 milliseconds | `GroupStop::Killed` |

#### Scenario: A gone record is not signalled
- **WHEN** a test starts `/bin/sh -c 'exit 0'`, waits for it, and calls `stop_process_group` with `/proc`, a record of its pid with no start ticks, and 2 seconds
- **THEN** it gives `GroupStop::Gone` in under one second
