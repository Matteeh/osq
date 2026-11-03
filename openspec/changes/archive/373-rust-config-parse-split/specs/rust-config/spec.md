## ADDED Requirements

### Requirement: Config reading steps
`parse_config` SHALL read the top-level keys of "Config file" through a few
named steps called in that requirement's order, each step reading adjacent
keys and each table read through one shared helper that gives the table's
default when the key is missing, so a new table adds one line to one step.
No function in the config kernel SHALL exceed clippy's `too-many-lines`
limit, and the first problem in the listed order SHALL still be the one
returned, across step boundaries.

#### Scenario: First problem across steps
- **WHEN** `parse_config` reads each row's text, where both keys hold a value of the wrong type
- **THEN** it fails, and the error's `key` is the row's:

| Text | Key |
|---|---|
| `maxConcurrency = "x"` and `timeouts = 1` | `maxConcurrency` |
| `vcs = 1` and `executor = 1` | `vcs` |
| `validator = 1` and `pi = 1` | `validator` |
| `claude = 1` and `limits = 1` | `claude` |
| `planning = 1` and `bannedWords = 1` | `planning` |
| `traceability = 1` and `land = 1` | `traceability` |
