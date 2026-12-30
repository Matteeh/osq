# Spec Delta: rust-linter

## ADDED Requirements

### Requirement: Remembered code tags
`build_link_graph` SHALL keep the "Code tags" of each Rust source in a
`FileMemo` of rust-specs "Remembered files", a source that does not parse
included, so a process that builds the graph again parses only the sources that
changed. The graph and its errors SHALL stay as "Link graph build" says.

#### Scenario: A source changed between builds
- **WHEN** a test builds the graph of a project whose one function implements `a/one` twice, then changes the tag to `a/two` and builds, then makes the source one that does not parse and builds
- **THEN** the `implements` edges end at `a/one`, `a/one` and `a/two`, and the last build gives `ScanError::Parse`
