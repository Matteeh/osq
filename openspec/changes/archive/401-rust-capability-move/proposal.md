---
title: "osq capability rename and split in Rust"
depends_on: []
verify: sh scripts/verify-rust.sh
creates:
  - name: rust-capability
    group: rust
features:
  reads: [spec-lint-and-approve, cli-foundation, rust-specs, rust-storage, rust-core]
---
## Goal

Renaming or splitting a capability is the one spec-maintenance command a
human still needs TypeScript for (change 168). This change ports
`osq capability rename <old> <new> --change <id>` and
`osq capability split <old> --map <file> --change <id>` to a new Rust
feature crate, `osq-feature-capability`, owned by the new capability
`rust-capability`.

The command writes the same files TypeScript writes: the REMOVED delta of
`<old>`, each target's ADDED delta with its moved blocks byte for byte, each
new target's `osq.yml` and generated Code ownership, and the proposal's
`generated` and `creates` keys and `## Generated` section. Goldens that
TypeScript printed prove it.

## Verify

`sh scripts/verify-rust.sh`

The script runs the Rust format check, clippy, every workspace test with
the corpus tests, and the mutation check on the changed lines. The new
tests compare the map, the proposal edit and the full move with
TypeScript-printed fixtures, scan scratch projects for naming files, and
run the command through the CLI registry.

## Non-goals

- New move kinds beyond rename and split.
- The lint check of a `generated` proposal (spec-lint-and-approve "Generated move lint"). Rust lint does not run it yet. TypeScript `osq lint` still does, and a generated change passes both.
- Reprinting the whole proposal frontmatter as the `yaml` package does.
- The `OSQ_SERVER` refusal. Rust has no remote CLI.

## Surface

- Added: `osq capability rename <old> <new> --change <id>` and `osq capability split <old> --map <file> --change <id>` in Rust (command, options `--change`, `--map`).
- Added: the capability `rust-capability` and the crate `osq-feature-capability`.

## Decisions

- ADR 022: the move is one feature crate. It reads specs through the specs kernel and finds the change through the storage kernel, and calls no other feature.
- ADR 023: the map, the proposal edit, the naming scan and the delta text are pure or small named functions. `generate.rs` orchestrates the IO.
- ADR 024: every public function names its `Implements:` and every test its `Covers:`.
- ADR 025: the delta files and `osq.yml` keep TypeScript's bytes. The proposal keeps TypeScript's keys and section, and its other lines stay as written.
- ADR 026: the living spec is parsed by the specs kernel, with no OpenSpec CLI.
- ADR 027: unchanged.
- ADR 028: one `capability` command, with `rename` and `split` as its first argument.
- ADR 029: no config key is read. The OpenSpec root is `openspec/`, as everywhere in Rust.
- ADR 030: no event is written. The command only writes files in an unapproved change.
- ADR 031: unchanged.
- ADR 032: synchronous, with no thread.
- ADR 033: unchanged.

## Assumptions

- The proposal edit changes only the `generated` and `creates` keys. TypeScript reprints the whole frontmatter: it folds a title longer than 80 characters onto two lines and turns flow lists such as `creates: [x]` into block lists. Rust keeps those lines as written. That is the same YAML, and the bytes equal TypeScript's for short plain frontmatter, which the goldens cover.
- The naming scan also skips `target/`, Cargo's build folder. TypeScript's scan walks it, which in this repository reads gigabytes of build output. The list differs only when `target/` holds a file naming the capability.
- Errors print as Rust prints every failure, `capability failed: <message>`, not TypeScript's `Error: <message>`.
- `osq capability` is listed last, after `watch`, as TypeScript lists it last in the Plumbing group.

## Contract

The deltas below hold the contract:

- rust-capability: the map, the proposal edit, the naming scan, the feature and the move.
- rust-cli: the registry and the reference table.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-capability/spec.md`: a new capability with "Code ownership", "Move map", "Generated proposal edit", "Naming files", "Capability feature" and "Capability move".
- `specs/rust-cli/spec.md`: MODIFIED "Feature registry" and "CLI reference table", each keeping its scenarios.

Shared files: tasks 1 and 2 both write `crates/features/capability/src/lib.rs`. Task 2 runs after task 1, and the watcher recertifies task 1 when its verify still passes.
