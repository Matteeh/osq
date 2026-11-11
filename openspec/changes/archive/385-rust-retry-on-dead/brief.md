---
queue_item: rust-retry-on-dead
queue_hash: sha256:a09479682d6085d7780632011e383e525050a5569108456b4a4d1d86614a816a
planner: null
date: 2026-11-11
---

### Goal

A task that dies in the Rust loop stays dead until a human runs `osq retry`. TypeScript's watcher spends one automatic attempt on deaths a fresh run can plausibly fix, which is what lets a queue run overnight. ADR 031 makes it the retry feature's reaction to `dead`.

### Context

As of 2026-11-11:

- TypeScript's `src/watcher/auto-retry.ts` retries the reasons in `ELIGIBLE_AUTO_RETRY_REASONS`, at most `gates.autoRetries` times (1 by default) since the last manual retry, and never when the new dead marker's fingerprint (`fingerprint.ts`) equals the previous one; that task is stuck. Provider failures have their own count and delay, `gates.providerRetries` and `gates.providerRetryDelaySeconds`.
- Rust `osq retry <id> <task>` exists (277, 324) and the feature reacts to `approved`. rust-config reads neither `autoRetries` nor the provider keys.
- The loop wakes at a deadline a pass reports, so a delayed retry needs no timer of its own.

### Requirements

- The retry feature reacts to `dead`: for an eligible reason, within the limit and with a new fingerprint, it retries the task as `osq retry` does and appends TypeScript's events; otherwise it marks the task stuck as TypeScript does, or leaves it.
- rust-config reads `gates.autoRetries`, `gates.providerRetries` and `gates.providerRetryDelaySeconds` with TypeScript's defaults, and init's template lists them.
- A provider retry waits its delay; say in the plan how the loop learns that deadline.
- Tests cover each eligible reason, an ineligible one, the limit, an equal fingerprint, a manual retry resetting the count, and a second delivery of the same event.

### Non-goals

- Retrying from the dead attempt's patch.
- Reopening tasks after a conflict; `rust-conflict-reaction` does that.
