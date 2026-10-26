## ADDED Requirements

### Requirement: Dead marker output
`read_dead_output(folder: &Path, task: &str) -> Option<String>` in
`osq-kernel-storage`, exported from the crate root, SHALL return the body
of `<folder>/.run/dead/<task>.md` after `markdown_body` and with ANSI escape
codes removed, as "Retry context" reads the body of a retained marker. It
SHALL return `None` when that file cannot be read or the body is empty. It
reads no other file, so a retained `<task>.<n>.md` never counts.

#### Scenario: Dead marker outputs
- **WHEN** `read_dead_output` reads task `1` of a scratch change folder whose `.run/dead/` holds the row's markers
- **THEN** it returns the row's output:

| Markers | Output |
|---|---|
| none | none |
| `1.md` holding `---\nreason: change_verify_red\n---\nerror: one\n` | `error: one\n` |
| `1.md` holding `---\nreason: change_verify_red\n---\n` ESC `[31merror` ESC `[0m: red\n` | `error: red\n` |
| `1.md` holding `no frontmatter\n` | `no frontmatter\n` |
| `1.md` holding `---\nreason: blocked\n---\n` | none |
| `1.1.md` holding `---\nreason: change_verify_red\n---\nerror: one\n` | none |
| `2.md` holding `---\nreason: change_verify_red\n---\nerror: two\n` | none |
