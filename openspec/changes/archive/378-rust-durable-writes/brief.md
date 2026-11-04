---
queue_item: rust-durable-writes
queue_hash: sha256:d63ddb007a0c6d999eed6593ab8c7d3c315c97cbd51ec08d38696d670c5ae3ef
planner: null
date: 2026-11-04
---

### Goal

ADR 030's delivery relies on each event line arriving in one write, and on markers surviving a crash. About fifteen Rust files open event logs and write markers on their own, and only the delivery cursor uses `write_durable`. One helper each keeps the rule in one place.

### Context

As of 2026-10-26:

- `osq_kernel_storage::write_durable` (`crates/kernel/storage/src/write.rs`, 326) writes and syncs. The delivery cursor is its only caller.
- Event appends open files themselves in run (`lock.rs`, `dead.rs`, `events.rs`), approve (reject record, steered, default branch, conflict), retry, archive (`regress.rs`), the sync kernel (`event.rs`, `stop.rs`, `recertify.rs`, `verify.rs`, `lib.rs`), vcs (`record.rs`) and the loop's delivery lock.
- This item touches most feature crates, so it runs after the items that change run, archive and approve.

### Requirements

- The storage kernel offers one event appender that writes a whole line in one `write` call and syncs, and marker writes go through `write_durable`.
- Every Rust event append and marker write uses them; a linter rule or test fails on a new `OpenOptions` append outside storage.
- Every file each command writes is unchanged byte for byte; existing goldens pass.

### Non-goals

- Changing event formats.
- TypeScript's writers.
