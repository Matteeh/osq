---
queue_item: rust-server-documents
queue_hash: sha256:83e8da54475d7776b1d92a358af4a98fab0f56ed46abc2b0559ac62f56c77244
planner: null
date: 2026-12-29
---

### Goal

The existing dashboard shows the same pages from the Rust server as from the TypeScript one.

### Context

The TypeScript server's documents are `/api/report`, `/api/graph`, `/api/system`, `/api/inbox`, `/api/docs`, `/api/server` and `/api/changes/<id>`, in `src/core/web/`. Their contract is the `web-inspection` spec. ADR 034 section 7 keeps paths, status codes and JSON unchanged in the first version.

### Requirements

- The feature that owns a document's facts offers it as a `Read` operation. The server crate names none of them.
- Fixtures printed by the TypeScript server prove each document, on projects with active, dead, blocked, archived and worktree changes.
- The plan lists the facts a document needs that no Rust feature reads today. If they are too many for one change, it splits by document, with `/api/inbox` and `/api/changes/<id>` first.
- History comes from the read model, and work in progress from its files on every request.

### Non-goals

- New fields, new documents or new screens.
- The static export.
