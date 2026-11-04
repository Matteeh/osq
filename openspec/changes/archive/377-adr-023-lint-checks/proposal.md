---
title: ADR 023 names the tests that pin its lint table
depends_on: [376]
verify: node --import tsx --import ./tests/git-test-env.ts --test tests/rust-adrs.test.ts
check: pnpm verify
features:
  reads: [cli-foundation, spec-lint-and-approve]
---
## Goal

376 added eight restriction lints, `allow-unwrap-in-tests` and a rustdoc
step to ADR 023 as a dated amendment, with
`tests/rust-workspace-lints.test.ts` and `tests/rust-clippy-settings.test.ts`
pinning the settings. ADR 023's `checks` still lists only
`tests/rust-adrs.test.ts`, so the ADR does not name the tests that hold its
lint table. This change adds them to `checks` and to its Enforcement list.

## Verify

`node --import tsx --import ./tests/git-test-env.ts --test tests/rust-adrs.test.ts`

It reads osq's decisions, checks ADR 023's checks against its row in rust-core
"Rust rebuild decisions", and checks that every listed check file exists. The
`check` runs `pnpm verify` at archive and land.

## Non-goals

- Changing any lint, `clippy.toml` or `scripts/verify-rust.sh`.
- Changing ADR 023's rule, Decision or amendment text.

## Surface

None

## Decisions

- ADR 023: its `checks` gains the two tests that pin the lint table its 2026-11-03 amendment added; the rule does not change.
- ADR 022: no crate changes.
- ADR 024: no Rust item or tag changes; the two tests already name their scenarios.
- ADR 025: no file formats change.
- ADR 026: no OpenSpec changes.
- ADR 027: no scheduling changes.
- ADR 028: no feature changes.
- ADR 029: no config changes.
- ADR 030: no feature events change.
- ADR 031: no loop changes.
- ADR 032: no runtime or thread changes; its row in the table stays as it is.

## Assumptions

- 376 lands first, so both test files exist on main before this change runs; `depends_on: [376]` holds it until then.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-core/spec.md`: MODIFIED "Rust rebuild decisions", where only ADR 023's sentence and its row's checks change.

No two tasks share a file.
