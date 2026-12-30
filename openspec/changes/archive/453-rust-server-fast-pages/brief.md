---
queue_item: rust-server-fast-pages
queue_hash: sha256:bc8cf23bd92fb52b38c9ac48c7172b177872418519ae3ae69412c11938bea65a
planner: null
date: 2026-12-30
---

### Goal

Every page of the dashboard shows its content within half a second, on a repository with hundreds of archived changes.

### Context

On 2026-12-30, with 441 archived changes and a busy machine, `/api/graph` took 5 seconds and 3.8 MB, `/api/report` 3.6 seconds and `/api/docs` 2.4 seconds. Each request reads the whole archive again, and the page asks for the graph and the report on every change event. An archived change never changes. The storage kernel has a read model (ADR 034 section 7).

The graph runs about 340 git commands: `cat-file`, `branch --list` and `diff --numstat` for each of 118 landed changes that keep a dead or regressed marker. `needs_model` in `crates/features/show/src/graph/change.rs` asks for the full model there, which reads land facts the graph never shows. The report runs 7 git commands, so its time goes on reading files.

### Requirements

- The plan starts with a measurement on an idle machine, and says where the time goes for each document.
- The answers stay the same, byte for byte, and a file change is still seen on the next request.
- The report, the graph and the docs each answer within 500 ms on this repository after the first request.

### Non-goals

- Changes to the documents or to `packages/ui`.
