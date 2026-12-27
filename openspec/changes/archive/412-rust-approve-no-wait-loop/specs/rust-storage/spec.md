## ADDED Requirements

### Requirement: Stack circles
`read_stack_circles` SHALL give the circles rust-core "Stack circle rule"
finds among the stacked approvals in the folders it is given, the ones directly
under rust-vcs `stacked_root`. A folder `<path>/<f>` is the stacked approval
`<f>`, whose lines are those of
`<path>/<f>/openspec/changes/<f>/.run/stacked-on`. A folder whose file is
missing or cannot be read as text is left out. It reads no git and writes
nothing.

#### Scenario: Circles on disk
- **WHEN** `read_stack_circles` reads the stacked folders `001-a`, whose file holds `002-b x overlap c`, and `002-b`, whose file is as the row says
- **THEN** it gives the row's circles:

| `002-b`'s file | Circles |
|---|---|
| holds `001-a x` | one, with the folders `001-a` and `002-b`, reject `002-b` |
| holds nothing | none |
| missing | none |
| holds the one byte `0xff`, then ` x` | none |
