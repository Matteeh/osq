---
title: The Rust config kernel reads osq.toml's tables in small steps, so adding a table never meets the function size limit
depends_on: []
verify: sh scripts/verify-rust.sh
features:
  reads: []
---
## Goal

`parse_config` reads all seventeen top-level keys in one function, at 79 of
clippy's 80 lines. The next table, such as the loop's poll for
rust-loop-wake or the stall and kill settings for rust-loop-supervise,
cannot be added without bending the design around the limit, as 363
already did with `read_land`. Split it now, with no change in behaviour,
so config shape is decided on its merits.

## Verify

`sh scripts/verify-rust.sh` runs the format check, clippy with pedantic
lints and its 80-line limit, every Rust test, and the mutation check on the
lines this change touches. Every existing config test passes as it is,
which proves the reading order and every error are unchanged.

## Non-goals

- New config keys or tables.
- Changing how a single table is read, or `read_land`'s signature.

## Surface

None

## Decisions

- ADR 022: the change stays in the config kernel.
- ADR 023: `parse_config` becomes a thin orchestrator over a few named steps and one helper, each well under the limit.
- ADR 024: the steps keep `Implements: rust-config/config-file`.
- ADR 025: `osq.toml` is read exactly as before.
- ADR 026: no OpenSpec changes.
- ADR 027: no scheduling changes.
- ADR 028: no feature changes.
- ADR 029: every default and every typed error stays as it is.
- ADR 030: no feature events change.
- ADR 031: no loop changes.
- ADR 032: no runtime changes.

## Assumptions

- rust-config "Config file" already fixes the reading order and errors; the new requirement only adds the step rule and one order test across step boundaries.

## Contract

The delta below holds the contract: rust-config "Config reading steps",
whose scenario pins the reading order across step boundaries. "Config file"
does not change.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-config/spec.md`: ADDED "Config reading steps".
