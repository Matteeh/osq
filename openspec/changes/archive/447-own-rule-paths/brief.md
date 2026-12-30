---
queue_item: own-rule-paths
queue_hash: sha256:ed083f67ccdff7e69720774f0a3bf8e745de24ad48403408d7959723f7d31b6e
planner: null
date: 2026-12-30
---

### Goal

Approving a change of this repository that edits a prompt or a managed block says so in red.

### Context

443 taught Rust osq to read `[notices]`, and left this repository's `osq.toml` alone. An osq that does not know a key refuses the file, and its watcher stops, so the key may land only after the build that reads it is installed. `osq.config.ts` lists two TypeScript files as `notices.rulePaths`; the Rust ones are `crates/core/src/managed/**` and `crates/features/run/src/prompt.rs`.

### Requirements

- `osq.toml` has `[notices] rulePaths` with the two TypeScript and the two Rust paths, equal to `osq.config.ts`, and the note at its end no longer lists the setting.
- `tests/osq-own-toml.test.ts` and `tests/notices-config.test.ts` prove it.

### Non-goals

- Other notice settings for this repository.
