## ADDED Requirements

### Requirement: Failed archive record
`archive_tried(folder: &Path) -> bool` in `osq-kernel-storage`, exported from
the crate root, SHALL say whether a change folder's `.run/archive-tried`, the
record of a failed archive that rust-archive "Done reaction" writes, is a file.

#### Scenario: Failed archive records
- **WHEN** `archive_tried` reads a scratch change folder with the row's files
- **THEN** it gives the row's answer:

| Files | Answer |
|---|---|
| `.run/approved` | false |
| `.run/archive-tried` holding `earlier\n` | true |
| `.run/archive-tried/x` | false |
