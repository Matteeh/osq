---
queue_item: rust-change-lock-holder
queue_hash: sha256:b66d4cc7c6d352fd00da4a83ebd883371c53f926a663ba440edecb3bbe9d9935
planner: null
date: 2026-10-27
---

### Goal

One writer per change, as ADR 031 decides. Today the delivery lock only says "taken"; a command that finds a change busy cannot tell a two-second write from a forty-minute task. The lock says who holds it, so the wait depends on the holder.

### Context

As of 2026-10-26:

- `crates/kernel/loop/src/delivery/lock.rs` takes `.run/delivery.lock` with `File::try_lock` for reaction delivery (ADR 030), and skips when it is held. It records nothing.
- Loop design brief Q5: the lock records its holder (task, verify or command), its pid and since when. Read-only commands never wait. A short operation makes a command wait up to about 30 s, then refuse. A running task or verify makes it refuse at once, saying what holds the lock, for how long, and what to do. The loop never waits; it skips the change this pass.

### Requirements

- The loop kernel offers one change lock with a holder record (kind, pid, start time) that every writer of a change takes, in place of the delivery lock's private one; delivery uses it unchanged in behaviour.
- A caller asks either to skip when busy (the loop) or to wait by the holder's kind (a command), with the wait from config.
- The refusal text names the holder, its age and the next step.
- A holder record left by a dead process never blocks: the lock itself is the truth, and the record is only read while the lock is held.
- Tests cover a free lock, each holder kind, a stale record with no lock, and the wait timing out.

### Non-goals

- Making every feature take the lock; each command adopts it in its own item.
- TypeScript's locks.
