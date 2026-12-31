# Spec Delta: rust-storage

## MODIFIED Requirements

### Requirement: Change lock file
`ChangeState::open_lock(&self) -> io::Result<ChangeLockFile>` SHALL open
`.run/delivery.lock` for the change without truncating it, creating it, the
`.run/` folder and the `.run/.gitignore` of rust-loop "Bookkeeping out of
git" when they are missing. It SHALL NOT create the change folder: when that is
missing it gives the error and makes nothing, because a change that was moved
away must not come back. rust-loop "Change lock" decides who waits and who
is refused; storage only holds the file.

- `ChangeLockFile::try_hold(&mut self, holder: &str) -> io::Result<bool>` SHALL
  try once to take the exclusive lock with std `File::try_lock`. When it is
  free it SHALL replace the file's text with `holder` and give `true`. When
  another handle holds it, it SHALL give `false` and change nothing.
- `ChangeLockFile::holder(&mut self) -> Option<String>` SHALL give the file's
  text, or nothing when it cannot be read.

Dropping a `ChangeLockFile` SHALL free the lock.

#### Scenario: One holder at a time
- **WHEN** a test opens a change's lock twice, holds it with `a longer record\n` through the first handle, tries `b\n` through the second, drops the first and tries again
- **THEN** the first handle's `holder` is empty before it holds the lock, the second handle's first try gives `false` while its `holder` gives `a longer record\n`, and its next try gives `true` and leaves the file holding exactly `b\n`

#### Scenario: Ignore rules beside the lock
- **WHEN** a test opens the lock of a change whose folder has no `.run/` folder, writes `mine\n` to `.run/.gitignore` and opens the lock again
- **THEN** after the first opening that file holds `/.gitignore\n/delivery.lock\n/delivered/\n.*.tmp\n`, and after the second it still holds `mine\n`

#### Scenario: Locks that do not open
- **WHEN** `.run/delivery.lock` is a folder and a test opens the change's lock, and then the lock of a change whose folder does not exist
- **THEN** each gives an error, and the missing change folder is still missing
