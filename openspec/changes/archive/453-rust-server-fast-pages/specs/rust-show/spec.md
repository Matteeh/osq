# Spec Delta: rust-show

## ADDED Requirements

### Requirement: Graph git commands
The graph operation SHALL start the same number of git commands however many
archived changes there are. Whether an archived change landed comes from the one
listing of the default branch's archive folder. The branch, the commit count and
the diff of a change, which no graph node shows, SHALL NOT be read.

#### Scenario: Git commands of a long archive
- **WHEN** a test counts the git commands of the graph operation on `show-project` with a landed archive, then commits three more archived changes with a dead marker and counts again
- **THEN** the second document has three more changes and the count is the same
