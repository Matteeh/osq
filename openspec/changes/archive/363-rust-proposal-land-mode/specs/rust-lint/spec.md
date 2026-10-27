## ADDED Requirements

### Requirement: Lint land mode
After the proposal rules, `lint` SHALL check the proposal's land keys with
rust-specs `read_proposal_land` of `proposal.md`, as ADR 031 section 5
says, each finding an error with the file
`openspec/changes/<folder>/proposal.md` and no section:

1. when `land` is `Invalid`, the message `proposal.md's land must be auto or
   manual`;
2. when `try_text` is set and the land mode is `auto`, the message
   `proposal.md sets try while land is auto; set land: manual or remove try`.
   The land mode is the `land` the proposal gives, or the config's
   `land.default` when it is `Absent`.

A proposal that cannot be read gives no land finding.

#### Scenario: Land findings
- **WHEN** a test writes the row's lines into the frontmatter of a lint fixture change whose lint gives no error, with the row's `osq.toml`, and runs `lint` on it
- **THEN** its errors are exactly the row's:

| Lines | `osq.toml` | Errors |
|---|---|---|
| `land: manual` and `try: pnpm preview` | none | none |
| `land: auto` | none | none |
| `land: later` | none | `proposal.md's land must be auto or manual` |
| `land: auto` and `try: pnpm preview` | none | `proposal.md sets try while land is auto; set land: manual or remove try` |
| `try: pnpm preview` | none | `proposal.md sets try while land is auto; set land: manual or remove try` |
| `try: pnpm preview` | `[land]\ndefault = "manual"` | none |
