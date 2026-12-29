## MODIFIED Requirements

### Requirement: Archive parity
The files `archive` leaves under `<root>` SHALL be the files TypeScript's
`archiveSpecFolder` in `src/watcher/archiver.ts` leaves for the same
project, byte for byte, apart from the blank line after `## Purpose` in a
living spec the archive creates (rust-specs "Delta merge"), the `archived`
event, whose time and key order differ, and the verify records "Archive verify" writes.

#### Scenario: Golden archive
- **WHEN** a test runs `archive` with the argument `007` on a fresh scratch copy of `tests/fixtures/project`, which holds `verify.cjs` holding `process.exit(0);` and a newline
- **THEN** the copy's files, by path relative to it, are exactly the files of `tests/golden/project`, each byte for byte, once the verify records are taken out of the copy: the archived folder's `.run/logs` folder and every `verify_ran` and `archived` line of its `.run/events/*.jsonl`, an event file left with no line counting as absent; and the copy has no `openspec/specs/beta` and no `openspec/changes/007-sample` folder
