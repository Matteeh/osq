## MODIFIED Requirements

### Requirement: Query rows
With any other argument, `query` SHALL run it with rust-storage
`query_history` on the root, made absolute, and never open a database itself.
It SHALL return a header line of the column names, then one line per row, each
line's cells joined by tabs and the lines joined by newlines with no newline
at the end.

#### Scenario: Paths in query values
- **WHEN** `query` runs `SELECT '<root>/a' AS p, '<home>/b' AS q` on a scratch copy of the `history` fixture, with `<root>` the copy's absolute path and `<home>` the `HOME` environment variable
- **THEN** the output is `p`, a tab, `q`, a newline, `./a`, a tab and `~/b`; when `HOME` is unset or empty, the second cell is `<home>/b` as written
