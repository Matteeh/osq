---
queue_item: rust-runs-after
queue_hash: sha256:96258240b3ec287acee9470220e9aa2ca3a49a8cce56bb7515c787ac21641b0b
planner: null
date: 2026-12-30
---

### Goal

Before approving, a person sees on the change's page which other changes it would wait for, and why.

### Context

Split out of 443. TypeScript's change document has `runsAfter`; the Rust one leaves it out, and the page treats it as unknown. The rules are about 450 lines in `crates/features/approve/src/approve/stack/`: `select.rs`, `changes.rs`, `capabilities.rs` and `waits.rs`. A feature may not use another feature, so they need to move to a kernel crate, with tests there.

### Requirements

- One place in the kernel says which changes an approval waits for, and `osq approve` and the change's document use it.
- The document's `runsAfter` equals TypeScript's on the fixtures.
- What `osq approve` does and prints does not change.

### Non-goals

- New reasons to wait.
