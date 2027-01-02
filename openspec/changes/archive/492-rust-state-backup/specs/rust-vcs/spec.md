# Spec Delta: rust-vcs

## ADDED Requirements

### Requirement: Paths in the home folder
`expand_home(path: &str, home: &Path) -> PathBuf` SHALL replace a leading `~`
alone or `~/` by `home`, and give any other path as it is, as the worktree root
is read.

#### Scenario: Expanded paths
- **WHEN** `expand_home` reads `~`, `~/kept`, `~other/kept` and `/kept` with the home `/home/me`
- **THEN** it gives `/home/me`, `/home/me/kept`, `~other/kept` and `/kept`
