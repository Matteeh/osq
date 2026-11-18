---
title: scope_files moves from the loop kernel to the specs kernel
depends_on: []
verify: node -e "const c=require('child_process');for(const a of [['pnpm',['verify']],['sh',['scripts/verify-rust.sh']]]){const r=c.spawnSync(a[0],a[1],{stdio:'inherit'});if(r.status!==0)process.exit(1)}"
features:
  reads: [rust-lint, rust-show, rust-run, cli-foundation, spec-lint-and-approve]
---
## Goal

The `lint`, `show` and `run` features depend on the loop kernel only for
`scope_files`, and `archive` uses nothing else of it outside its tests.
That one import pulls `notify` into them and rebuilds them on every loop
change, while the loop is the crate under most work. `scope_files` is
built on the specs kernel's `scope_covers_path`, so it moves there, with
its rule, its table and its test.

## Verify

The command runs `pnpm verify`, then `sh scripts/verify-rust.sh`. The
first proves ADR 027's checks name the moved test; the second builds every
crate against the new place, runs the moved fixture test, the specs
kernel's public API test and the link gates with this change's deltas, and
the mutation check on the lines the change touches.

## Non-goals

- Changing what `scope_files` returns; the rule and the table are copied word for word.
- Moving `append_line` out of the storage kernel.
- A gate that keeps the four features off the loop kernel later.
- The loop's `tests/fixtures/repo/`; its schedule tests still read it, so it stays whole.

## Surface

None

## Decisions

- ADR 022: a feature reads kernels only; `scope_files` moves down to the specs kernel, and `lint`, `show` and `run` drop the loop kernel from their dependencies; `archive` keeps it as a dev-dependency for its delivery test.
- ADR 023: the moved code keeps its doc comments; no lint is loosened.
- ADR 024: the function's tag becomes `Implements: rust-specs/scope-files` and its test's `Covers: rust-specs/scope-files-of-the-fixture-repository`, in the same task that removes rust-loop's requirement, so no tag dangles.
- ADR 025: no file formats change.
- ADR 026: the specs kernel's public API table gains `scope_files` in its `owners` row.
- ADR 027: its checks name `crates/kernel/specs/tests/scope_files.rs` in place of the loop's test.
- ADR 028: no feature changes behaviour.
- ADR 029: no config changes.
- ADR 030: no feature events change.
- ADR 031: the loop kernel still depends on no feature; it calls the specs kernel's `scope_files` in `active.rs`.
- ADR 032: no runtime changes.

## Assumptions

- The four features' sources use nothing from the loop kernel but `scope_files`, and `archive`'s tests use `run_command` and the loop types; checked with grep on 2026-11-17 at b9471ebc.
- The loop's own tests other than `scope_files.rs` do not call `scope_files`.

## Contract

The rust-specs delta holds the contract: "Scope files" is rust-loop's
requirement with the crate and the fixture path changed, and "Public API"
gains `scope_files`. rust-loop removes its "Scope files". rust-archive's
"Missing verify paths" and rust-core's "Rust rebuild decisions" change
only the names of the old place.

## Human steps

None

## Delta

- `specs/rust-specs/spec.md`: ADDED "Scope files"; MODIFIED "Public API".
- `specs/rust-loop/spec.md`: REMOVED "Scope files".
- `specs/rust-archive/spec.md`: MODIFIED "Missing verify paths", one name.
- `specs/rust-core/spec.md`: MODIFIED "Rust rebuild decisions", ADR 027's sentence and row.

Task 1 and task 3 share `crates/kernel/loop/src/lib.rs`: task 1 turns its
export into a re-export of the specs kernel's function so the features still
build, task 2 moves the features to the specs kernel, and task 3 removes the
re-export.
