## ADDED Requirements

### Requirement: Show land mode
When rust-specs `read_proposal_land` of the change's `proposal.md` gives a
`land` other than `Absent`, or a `try_text`, `show`'s text SHALL hold,
directly after its `Approval:` line, `Land: <mode>`, the mode being the
proposal's or, when it is `Absent` or `Invalid`, the config's
`land.default`, and then, when `try_text` is set, `Try: <try_text>`. A
proposal with neither key prints no land line, so "Show text" stays
TypeScript's text for it; these lines are Rust's only addition to it.
`show --json` does not change.

#### Scenario: Land lines
- **WHEN** a test adds the row's lines to the frontmatter of `001`'s proposal in a scratch copy of `tests/fixtures/show-project` and runs `show` with `1`
- **THEN** the output is `active-001.txt` with the row's lines inserted after its `Approval:` line

| Lines | Inserted |
|---|---|
| `land: manual` and `try: pnpm preview` | `Land: manual`, `Try: pnpm preview` |
| `land: auto` | `Land: auto` |
| `try: pnpm preview` | `Land: auto`, `Try: pnpm preview` |
