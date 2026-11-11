---
title: Rust osq run kills a task that adds a dependency the project denies
depends_on: []
verify: sh scripts/verify-rust.sh
features:
  reads: [rust-vcs, rust-specs, rust-loop, rust-core, rust-storage, languages, watcher-and-harness]
---
## Goal

An executor under the Rust run feature can add any dependency. TypeScript's
watcher compares each scoped manifest before and after the task, records
what was added, and kills the task as `denied_dependency` when an accepted
ADR's `denies` names an added package. With this change Rust `osq run` does
the same after its scope audit, for `package.json` and `Cargo.toml`, so a
denied package never reaches a verified task.

## Verify

`sh scripts/verify-rust.sh`

It runs the Rust format check, clippy, every workspace test and the mutation
check on the lines the change touches. The run feature's new
`run_manifest_names.rs` proves the two manifest readers row by row, and
`run_dependencies.rs` runs `run` with a fake pi that edits the manifests,
in a git repository with an ADR that denies two packages.

## Non-goals

- Checking licences or advisories.
- Other languages' manifests.
- Config keys for the gate. The brief asks for them, but TypeScript has none: the deny list is the `denies` of accepted ADRs, and this change reads the same. So rust-config and init's template do not change.
- Writing a `measures` event, which is where TypeScript keeps its baseline.
- A languages kernel in Rust; the two readers sit in the run crate, as its test-folder and lock-file rules do.

## Surface

- Added: under Rust `osq run`, the event `dependencies_added` in a task's stream when the task added a package to a scoped `package.json` or `Cargo.toml`.
- Added: under Rust `osq run`, the dead reason `denied_dependency`, with TypeScript's two marker bodies.

## Decisions

- ADR 006: the gate is deterministic: manifest text against the last commit, and the ADRs' `denies`.
- ADR 017: language-specific reading stays in one module of the run crate, and the gate handles the two manifest kinds it can read and no other.
- ADR 022: the run feature reads through the vcs, specs and loop kernels and calls no other feature.
- ADR 023: the readers are pure functions over text; the gate is a thin orchestrator holding the IO.
- ADR 024: new code is tagged `Implements: rust-run/dependency-gate` or `rust-run/manifest-dependency-names`, and each test names its `Covers:` scenario.
- ADR 025: the `dependencies_added` event and the `denied_dependency` marker keep TypeScript's format.
- ADR 026: no spec parsing changes; ADRs are read with the specs kernel's `read_decisions`.
- ADR 027: no scheduling changes.
- ADR 028: `RunFeature` keeps its commands.
- ADR 029: no config key is added; the config kernel is not touched, and `toml` is used here to read a Cargo manifest, not osq's config.
- ADR 030: `dependencies_added` is appended before `dead`, in the task's stream.
- ADR 031: this is a gate inside the run step, before the step ends.
- ADR 032: the gate is synchronous and runs in the run command.

## Assumptions

- The baseline is the manifest in the tree's last commit, read with git, where TypeScript stores the names in a `measures` event when the task starts. In an osq worktree the two are the same, since a task starts from a clean tree. In a checkout with git off for osq, a manifest edit that was never committed counts as added by every later task until it is committed.
- `Cargo.toml` is parsed with the `toml` crate the workspace already has, which the run crate gains as a dependency, where TypeScript has its own scanner. The error lines were checked against the crate for the five rows TypeScript's spec lists, and they agree. The strict parser refuses some text TypeScript's lenient scanner reads; such a manifest counts as unreadable, which kills the task only when an ADR denies something.
- A `package.json` that is not JSON gives no names and no error, as in TypeScript, so a task can hide an addition by breaking that file; its verify then has to catch the broken manifest.
- osq's own ADRs deny nothing for Rust crates today, so on this repository the gate only records additions.

## Contract

The delta below holds the contract: rust-run "Manifest dependency names"
and "Dependency gate" (added). "Run scope audit" and "Run verdict" keep
their text; the gate runs between them.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-run/spec.md`: ADDED "Manifest dependency names" and "Dependency gate".

One task.
