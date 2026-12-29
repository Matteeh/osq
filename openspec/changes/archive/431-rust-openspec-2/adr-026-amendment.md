# Amendment of ADR 026

Two texts for `decisions/026-openspec-in-rust.md`. Copy what is between the lines
`BEGIN` and `END`, without those lines, with one blank line before and after.

## Text 1, at the end of the section "Status", before "## Context"

BEGIN
Amended on 2026-12-29 for OpenSpec 2.x: the amendment after the decision says
what osq follows and where it differs on purpose.
END

## Text 2, before the heading "## Enforcement"

BEGIN
## Amendment: OpenSpec 2.x (2026-12-29)

The parity checks compare osq with OpenSpec 2.4.2, pinned in
`packages/openspec-parity`, which nothing else uses. TypeScript osq keeps its
own pin of 1.13.1 until it is deleted.

- **Followed.** A living spec that a merge creates has a blank line after
  `## Purpose`, as `openspec archive` writes since 2.1.1. Existing specs keep
  their bytes.
- **Followed, as a blocking rule.** A delta spec with text that archiving
  leaves out is refused, because that text would be lost without notice.
  OpenSpec warns about it since 1.14.2.
- **Not followed.** OpenSpec warns since 1.14.1 when a requirement's text is
  over 500 characters, and fails under `--strict`. osq has no such limit. On
  2026-12-23, 772 of osq's 1,319 requirements were longer, with a median of
  596 characters. An osq requirement holds the exact rules an executor builds
  from, and splitting one by length would scatter them. The parity check takes
  an item that fails on this rule alone as passed, and forgives no other.
END
