---
queue_item: rust-server-pages
queue_hash: sha256:27e26c0ad0922bf551e0cebe964d66b84ef51f3e052d757f5cf6820060c69ae7
planner: null
date: 2026-12-30
---

### Goal

The dashboard's report, specs, system and docs pages show the same from the Rust server as from the TypeScript one.

### Context

Change 438 brought `/api/changes/<id>`, and `/api/inbox` was there before. `/api/report`, `/api/graph`, `/api/system`, `/api/docs` and `/api/server` are left. Their contract is the `web-inspection` spec. 438 shows the way to work: goldens that TypeScript prints, compared as JSON.

### Requirements

- The feature that owns a document's facts offers it as a `Read` operation. The server crate names none of them.
- Goldens printed by the TypeScript server prove each document.
- The plan first lists the facts that no Rust feature reads today. If they are too many for one change, it splits by document, with `/api/report` and `/api/system` first.
- History comes from the read model, and work in progress from its files.

### Non-goals

- New fields or new screens. The start page of the new design gets its own item.
- The static export.
