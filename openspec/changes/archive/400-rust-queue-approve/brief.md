---
queue_item: rust-queue-approve
queue_hash: sha256:4f9df101d673cfff4ea4b683cef3a1f45faf7a643635f5530e7f4da28cae8264
planner: null
date: 2026-11-22
---

### Goal

ADR 021's human gate is one `osq queue approve` over the whole queue. The Rust `queue` command only prints the read-only projection.

### Context

- TypeScript's `osq queue approve` records the hash of every queue item and clears an autopilot stop (`src/cli/queue.ts`, records in `openspec/.run/queue-approval.md` and `autopilot-stop.md`).
- An item whose text no longer matches its recorded hash, or has none, is not approved.

### Requirements

- `osq queue approve` writes the queue approval record with who approved, when, and each item's hash, in the format TypeScript writes, and clears an autopilot stop.
- `osq queue` and the inbox show each item as approved, unapproved or changed since approval.

### Non-goals

- Autopilot acting on the record.
