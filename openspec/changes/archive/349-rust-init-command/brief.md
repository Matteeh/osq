---
queue_item: rust-init-command
queue_hash: sha256:db3c263f6eca870f09dfa9a2bd436a8210e3a1a29b74f2d5594d135fe1b368ca
planner: null
date: 2026-10-26
---

### Goal

`osq init` is the first command on a new project. Rust has none, so a Rust-only osq could not start a project. Port it, writing `osq.toml` in place of `osq.config.ts` (ADR 025, ADR 029).

### Context

As of 2026-10-24:

- TypeScript: `src/cli/init.ts` copies `templates/` and writes the config; the copied files belong to the consumer.
- Rust reads `osq.toml` through the config kernel (ADR 029).
- A new feature crate edits the root `Cargo.toml` and the CLI registry, so this follows `rust-manual-command`.

### Requirements

- Rust `osq init` writes the same folders and files as TypeScript, with `osq.toml` holding the defaults in place of `osq.config.ts`, and the same text and refusals.
- Tests run it in scratch folders and compare with TypeScript's `dist`, with the config file as the one intended difference.

### Non-goals

- `osq setup` and the harness configuration.
