## ADDED Requirements

### Requirement: Rendered project rules block
The specs kernel SHALL give `render_rules_block(records: &DecisionRecords)
-> Option<String>`, exported from the crate root, as TypeScript's
`renderRulesBlock` gives it: the expected block "Project rules block"
describes for the ADRs in `records`, or `None` when no ADR is system-wide.
`project_rules_errors` SHALL compare against the same text. The function
reads no file.

#### Scenario: Rendered rules blocks
- **WHEN** `render_rules_block` runs on records holding the row's ADRs, each built as `read_decisions` reads a file whose frontmatter is the row's
- **THEN** it gives the row's text, written with `\n` escapes:

| ADRs | Text |
|---|---|
| none | none |
| `001-a.md` with `status: proposed`, `applies_to: all`, `rule: A.` | none |
| `002-b.md` with `status: accepted`, `applies_to: [alpha]`, `rule: B.` | none |
| `001-a.md` with `status: accepted`, `applies_to: all`, `rule: A.`, and `003-c.md` with `status: accepted`, `applies_to: all`, `rule: C.` | `<!-- OSQ:RULES:START -->\n## Project rules\n\n- A. ADR 001\n- C. ADR 003\n<!-- OSQ:RULES:END -->` |
