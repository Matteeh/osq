---
queue_item: rust-server-docs
queue_hash: sha256:cb6c42dec96c4bef9ad1f0b479a8b44080d9c364d148f6ae12d7941ae22d441a
planner: null
date: 2026-12-30
---

### Goal

The last page of the dashboard, the docs page, shows the same from the Rust server as from the TypeScript one.

### Context

Change 442 brings `/api/report` and `/api/graph`. `/api/docs` is left; it holds the capability pages and the code map that the system graph gives. `/api/server` is left too; the dashboard asks for it only in server mode. No page loads `/api/system`.

### Requirements

- The feature that owns the facts of the docs page offers them as a `Read` operation. The server crate names none of them.
- Goldens printed by the TypeScript server prove the document.
- The plan says whether `/api/server` fits here or belongs with `osq server start` in `rust-server-ui`.

### Non-goals

- `/api/system` as a document of its own.
- New fields or new screens.
