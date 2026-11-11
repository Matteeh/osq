---
queue_item: rust-run-dependency-gate
queue_hash: sha256:992613b5ad7b76e291bcb2237b29d85b17aa082037ca88fd00cfb1515d7a5626
planner: null
date: 2026-11-11
---

### Goal

An executor under the Rust run feature can add any dependency. TypeScript's watcher compares the manifests before and after the task and kills it as `denied_dependency`, which is how the project's rule "adding one needs an ADR" holds without a human reading every diff.

### Context

As of 2026-11-11:

- TypeScript's `src/watcher/dependencies.ts` reads the package names of each manifest before and after, appends `dependencies_added`, and kills the task when the gate in `config.gates` denies the addition. The languages adapter (ADR 017) gives each language's manifest, so Cargo manifests count too (198, 199).
- Rust core has the `dependencies_added` event and the `denied_dependency` dead reason, and storage reads the event for show and report. The run feature has no such gate.

### Requirements

- After the scope audit, Rust `osq run` records the dependencies the task added, for `package.json` and `Cargo.toml` manifests, and kills the task as TypeScript does when the config denies them, with TypeScript's event and marker.
- rust-config reads the gate's keys with TypeScript's names and defaults, and init's template lists them.
- Tests cover an allowed addition, a denied one in each manifest kind, a removed dependency and a manifest that does not parse.

### Non-goals

- Checking licences or advisories.
- Other languages' manifests.
