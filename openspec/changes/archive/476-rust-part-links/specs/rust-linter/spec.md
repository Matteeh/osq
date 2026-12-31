# rust-linter

## ADDED Requirements

### Requirement: Member uses
`workspace_member_uses(root: &Path) -> Result<Vec<MemberUses>, ScanError>` in
`osq-kernel-linter` SHALL give every member of the workspace at `root` in
manifest order, each with its folder as `member` and, as `uses`, the folders of
the members whose package its `[[package]]` entry in the root's `Cargo.lock`
lists in its `dependencies`, in manifest order. A crate that only tests need
counts too, because the lock does not tell them apart; a package that is no
member does not. It reads the members and the lock as "Direct dependents" does,
with the same `ScanError`.

#### Scenario: Members and what they use
- **WHEN** the workspace has the members `z`, `a` and `deep/b`, named `top`, `middle` and `low`, first without a `Cargo.lock`, and then with one in which `top` uses `low`, `middle` and `serde`, `middle` uses `low`, and `low` uses `serde`
- **THEN** the first gives a `ScanError` that names `Cargo.lock`
- **AND** the second gives `z` with `a` and `deep/b`, `a` with `deep/b`, and `deep/b` with nothing
