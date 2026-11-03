---
queue_item: land-verify-red-says-retry
queue_hash: sha256:56593e615f1b499a075593f781c219349a30913442799fbc163dd470887b2596
planner: null
date: 2026-11-03
---

### Goal

When `osq land <id>` stops because the merged verify went red (`sync_verify_red`), osq tells the human to run `osq plan <id>`. On 2026-10-27 357's land went red only because stray processes failed a doctor test, and the fix was `osq retry 357 change` once they were gone; replanning would have changed nothing. The stop names both ways out, so the human picks the right one from the evidence.

### Context

As of 2026-10-27:

- TypeScript `src/core/vcs/land-checks.ts` prints `<folder> needs steering: change regression (sync_verify_red); run osq plan <id>`, and `readArchivedNextStep` in `src/core/status/next-step.ts` gives `osq plan <id>` for every archived steering trigger.
- `osq retry <id> change` already clears a land stop on an archived change (cli-foundation "Retrying a land stop on an archived change").
- Rust's show next step (`crates/features/show/src/model/next.rs`) and inbox line (`crates/features/inbox/src/needs/line.rs`) mirror TypeScript's.

### Requirements

- For an archived change whose only steering trigger is the `sync_verify_red` regression, land's refusal, status, show and inbox say to run `osq retry <id> change` when the failure came from outside the change, or `osq plan <id>` when the change itself must change. Conflict and requirement-changed stops keep `osq plan <id>` alone.
- Rust show and inbox give the same text as TypeScript.

### Non-goals

- Deciding by itself whether a red verify came from the change.
- Retrying automatically.
