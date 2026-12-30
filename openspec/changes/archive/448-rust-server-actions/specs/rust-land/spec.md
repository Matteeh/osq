# Spec Delta: rust-land

## MODIFIED Requirements

### Requirement: Land feature
`osq-feature-land` SHALL expose one public item, the unit struct
`LandFeature`, which implements rust-core's `Feature`, holds no state, as
ADR 028 says, and derives `Clone`, `Copy`, `Debug` and `Default`. Its
`name` SHALL be `land`, and its `commands` SHALL be exactly three
`Command`s, in this order: `land`, with the summary
`land an archived change onto the default branch` and the usage `<id>`;
`sync`, with the summary `merge the default branch into a change's branch`
and the usage `<id>`; and `message`, with the summary
`print an archived change's land commit message` and the usage `<id>`.
`land` SHALL have the access `Human`, and the other two the access `Local`.

The land scenarios run on scratch git repositories under
`CARGO_TARGET_TMPDIR`, with no network and no remote. A land repository
is one such repository: a checkout on `main` whose local git config sets
`user.name`, `user.email` and `commit.gpgSign` to `false`, holding one
commit with `src/one.txt` holding `one\n` and `notes.txt` holding
`notes\n`, and an untracked `osq.toml` holding
`[vcs]\nenabled = true\nauthor = "osq <osq@example.invalid>"\n`. A
worktree change `<folder>` in it is a branch `osq/<folder>` cut from
`main` with a worktree outside the checkout, whose one more commit writes
`src/one.txt` holding `two\n` and the archived folder
`openspec/changes/archive/<folder>`. The fixture change is the worktree
change `001-alpha-orders` whose archived folder is a copy of
`tests/fixtures/land-change/001-alpha-orders`.

#### Scenario: Land feature commands
- **WHEN** a test reads `LandFeature`'s name and commands
- **THEN** the name is `land`, and the commands are, in order, `land` with the summary `land an archived change onto the default branch`, `sync` with the summary `merge the default branch into a change's branch`, and `message` with the summary `print an archived change's land commit message`, each with the usage `<id>`, and their access is `Human`, `Local` and `Local`
