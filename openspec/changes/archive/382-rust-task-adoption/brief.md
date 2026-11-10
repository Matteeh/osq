---
queue_item: rust-task-adoption
queue_hash: sha256:4efba10f19a0ae2184c7532a421ff3e85096bb8b3d6bc5a4b28e046ac27d704e
planner: null
date: 2026-11-10
---

### Goal

ADR 032 section 3: a task and its verify outlive a loop restart; on start the loop adopts each recorded process that is still alive, watches it through a pidfd where the OS has one or the poll otherwise, and finishes it from files as for its own child. Split out of rust-loop-supervise on 2026-11-04.

### Context

As of 2026-11-04:

- pi's stdout is piped into the osq process, and the run feature turns each line into an event as it arrives; if the loop dies, the pipe closes and pi dies on its next write.
- rust-loop-supervise (380) records pi's pid, group and start ticks in `.run/running/<task>.process.json` and gives `process_record_alive`; the run lock `.run/running/<task>.pid` still holds osq's pid.
- The run feature does verify, scope audit, done and commit after pi exits, all in the same `run` call.
- rust-loop-reap (381) reaps a running lock whose osq pid is gone as `crashed` (the run feature records the death in reaction to `lock_reaped`) and stops a live recorded group whose task has no kept lock as a stray.

### Requirements

- pi's output goes to a file in the change's `.run/` instead of a pipe, and the run feature reads events from that file, so pi keeps running when osq stops.
- Verify runs are recorded, so the reaper stops an old verify group as a stray; an adopting run reruns verify.
- A `run` of a task whose live record names a process still alive adopts it: it polls that process, then finishes the task from the output and exit files exactly as if it had started it.
- A record whose process is gone, or whose pid was reused, is finished from its files as a crash.
- The loop's reaping leaves a lock whose osq is gone but whose process record is alive to adoption, instead of reaping it and stopping the group.
- Tests kill the osq side mid-task with a fake pi that ends on its own, then prove a second `run` finishes it done, and dead for a gone process.

### Decided

Decided with the human on 2026-11-10:

- Exit status: the runner starts pi through a small `sh -c` wrapper that writes pi's exit code to `.run/output/<task>.exit` when it ends; pi's stdout and stderr go to `.run/output/<task>.jsonl` and `.stderr`. Both the own-child path and the adopted path read the same files.
- Verify is rerun, not adopted: its record only lets the reaper stop the old verify group as a stray, and the adopting run starts verify again. ADR 032 section 3 is amended to say so.
- Waiting: poll `process_record_alive` and the output file on an interval from config, with the stall and task timeout measured from the record's start; no pidfd and no new crate. ADR 032 notes the departure from its pidfd wording.
- Plan only after rust-loop-reap (381) lands, against its real reap code.

### Non-goals

- Reaping strays (rust-loop-reap).
- The watch service.
