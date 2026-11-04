---
queue_item: rust-loop-pass-skeleton
queue_hash: sha256:6486d6698bf9f703eb27ac184bd9503ee8f979ad09a60cf77fcc042aebfe8402
planner: null
date: 2026-11-03
---

### Goal

ADR 031 says the loop holds no feature's behaviour: a pass is housekeeping, read holds, schedule, deliver, wait. ADR 032 gives each running change one lane thread that reports only finished or failed. The loop kernel has the parts (`active_schedule`, `take_change_lock`, `run_command`) but no pass. This item builds the pass and the lanes, so later items add waking, supervision and reaping into fixed places.

### Context

As of 2026-11-02:

- `crates/kernel/loop` exports `active_schedule` (ADR 027's start rule), `take_change_lock` with its holder record (366) and `run_command` with delivery (ADR 030, 326). Its only dependencies are core and kernel crates.
- The holds the TypeScript watcher reads: usage pause (`.run/paused.md`), provider outage, autopilot stop, and a new osq build. Rust storage already reads pause and stop (280).
- rust-vcs-trial-merge gives the vcs kernel a trial merge without writing; ADR 031 section 4 makes it a housekeeping step each pass for every running change, with the later change in land order yielding.
- ADR 031 Enforcement: "the pass skeleton item adds a loop kernel test that the loop kernel depends on no feature crate and that a pass runs only the five steps of section 2."

### Requirements

- One loop kernel function runs a pass in ADR 031 section 2's order. Housekeeping is the trial merge of each running change for now, appending a conflict event as ADR 031 section 4 says; other housekeeping steps are later items.
- Holds are read into one value that the schedule step takes as input; a held project starts nothing and still delivers.
- Each start runs on a lane: one OS thread per running change that runs that change's commands through `run_command`, one at a time, and sends only finished or failed over a channel. A lane that panics fails only its change, and the loop records it as an event.
- The loop never waits on a change lock; a held lock leaves that change for the next pass.
- A test proves the loop kernel depends on no feature crate, and tests drive a pass with fixture changes and features registered by the test: a start, a hold, a conflict, a busy lock and a panicking lane.
- ADR 031's `checks` gains those tests.

### Non-goals

- Waking, the poll and timers (rust-loop-wake).
- Adoption, stall detection, hard caps and kills (rust-loop-supervise); reaping (rust-loop-reap).
- An `osq watch` command (rust-watch-service).
- Any reaction (retry, archive, plan, validator, autopilot); each is its own item.
