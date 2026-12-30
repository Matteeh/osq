---
queue_item: rust-status-speed
queue_hash: sha256:71c8356713e5cd87d7c2d39f7a7d857914eaf2e34cf293c735ccea45f2755578
planner: null
date: 2026-12-29
---

### Goal

`osq status` answers in well under a second, and its time does not grow with every archived change.

### Context

On 2026-12-29, with 428 archived changes, `osq status` took 3 seconds on a quiet machine, and 21 seconds in another session. It started 1,183 git processes, up to three for each archived change: `cat-file -e` to see whether `main` holds the archived folder (428), `branch --list` for its branch (428), and `diff --numstat` against `main` (327). It also reads the files of every archived change again. The bare `osq` and `osq inbox` take about 2 seconds. Since 425, storage keeps a read model that is updated and not rebuilt, and a repeat query over it takes 0.13 seconds. The server serves the same facts, so `rust-server-documents` needs them to be cheap too.

### Requirements

- The number of git processes `osq status`, `osq inbox` and the bare `osq` start does not grow with the number of archived changes. A test counts them for two archive sizes.
- What a landed change's status line needs from its archived files comes from the read model, or is not read at all.
- The text and JSON of the three commands stay the same, byte for byte, on this repository and on the existing goldens.
- The plan measures the three commands on this repository before and after, and records the times.

### Non-goals

- Changing what the commands show.
- The speed of `osq land`, `osq archive` or the watcher.
