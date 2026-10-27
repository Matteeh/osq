---
title: Rust osq lint checks a proposal's land mode and try command
depends_on: []
verify: node -e "const c=require('child_process');for(const a of [['pnpm',['verify']],['sh',['scripts/verify-rust.sh']]]){const r=c.spawnSync(a[0],a[1],{stdio:'inherit'});if(r.status!==0)process.exit(1)}"
features:
  reads: [rust-init, rust-doctor, cli-foundation, spec-lint-and-approve]
---
## Goal

The loop will land a change by itself only when its planner said it may.
ADR 031 section 5, from the Loop design brief's Q1, puts that in the
proposal: `land: auto` or `land: manual`, with an optional `try:` saying how
a human tries a manual change, and `osq.toml` holds the default. This change
makes Rust osq read and check those keys now, so plans carry them before
the loop acts on them: core names the two modes, the specs kernel reads the
keys, the config kernel reads `[land] default`, `osq lint` refuses a bad
value and a `try` on an auto change, `osq show` prints the mode when a
proposal sets it, and the planner block tells planners when to choose
`manual`.

## Verify

The verify runs `pnpm verify` and then `sh scripts/verify-rust.sh`, and
fails when either fails. The TypeScript side proves the planner block in
`PLANNER.md`, its template and TypeScript's constant stay byte for byte
equal; the Rust side runs each crate's new tests, the init and doctor
goldens printed again from TypeScript's build, and the mutation check.

## Non-goals

- The loop acting on the mode, the ready-to-try state, and land refusing an
  auto land.
- TypeScript lint and show: TypeScript reads neither key and ignores them.
- `osq show --json` and the approve command's own text.

## Surface

- Added: proposal frontmatter keys `land` (`auto` or `manual`) and `try` (text).
- Added: `osq.toml` table `[land]` with the key `default` (`auto` by default).
- Added: Rust `osq lint` errors `proposal.md's land must be auto or manual` and `proposal.md sets try while land is auto; set land: manual or remove try`.
- Changed: Rust `osq show` prints `Land: <mode>` and `Try: <text>` after `Approval:` when a proposal sets `land` or `try`.
- Changed: the planner block in `PLANNER.md` gains one bullet on choosing `land: manual`.

## Decisions

- ADR 001: TypeScript config loading is untouched; the default lives only in `osq.toml`.
- ADR 004 and ADR 005: no OpenSpec validator changes; unknown frontmatter keys already pass it.
- ADR 010: the validator is untouched.
- ADR 012: the watch service is untouched.
- ADR 015: the MCP tools are untouched.
- ADR 018 and ADR 019: planners read the new bullet in the same planner block; nothing else about them changes.
- ADR 021: autopilot is untouched.
- ADR 022: `LandMode` sits in core, the key reader in the specs kernel and the default in the config kernel; lint and show read them, and no feature calls another.
- ADR 023: each new item is small, named and documented.
- ADR 024: each new requirement is tagged on its code and named by its tests.
- ADR 025: the proposal keeps its format and gains two optional keys; `osq.toml` gains a table.
- ADR 026: the keys are read in the specs kernel with its frontmatter parser.
- ADR 027: no scheduling changes.
- ADR 028: lint and show keep their command shapes.
- ADR 029: `[land]` is read like every table: typed, defaulted, strict about unknown keys.
- ADR 030: no feature events change.
- ADR 031: this is section 5's land mode, read and checked; acting on it comes later.

## Assumptions

- `osq show` prints the land line only when the proposal sets `land` or `try`, so its text stays TypeScript's for every other change and the show goldens do not move. A change that relies on the default shows no line.
- The planner bullet reads: "Set `land: manual` in the proposal frontmatter when a human must try the change before it lands, with `try:` saying how, such as a command that starts a preview; leave `land` out when the checks are enough, and put every check a machine can run in `check:`." TypeScript osq ignores both keys until the loop reads them.
- The init and doctor goldens hold the planner block, so task 6 copies the bullet into Rust's block and the doctor fixture and prints the init goldens again from TypeScript's build.

## Contract

The deltas below hold the contract.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/rust-core/spec.md`: ADDED "Land modes".
- `specs/rust-specs/spec.md`: ADDED "Proposal land"; MODIFIED "Public API" (the three new `document` items, plus `render_rules_block`, which 349 exported and its test already lists).
- `specs/rust-config/spec.md`: ADDED "Land settings"; MODIFIED "Config file" (`land` among the keys, scenarios kept).
- `specs/rust-lint/spec.md`: ADDED "Lint land mode".
- `specs/rust-show/spec.md`: ADDED "Show land mode".

No two tasks share a file.
