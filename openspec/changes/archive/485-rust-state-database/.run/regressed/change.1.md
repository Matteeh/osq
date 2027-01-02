---
reason: commit_failed
---
git -c core.quotepath=false restore --source=HEAD --staged --worktree -- Cargo.lock crates/kernel/storage/Cargo.toml crates/kernel/storage/src/files.rs crates/kernel/storage/src/files/database.rs crates/kernel/storage/src/files/place.rs crates/kernel/storage/src/lib.rs crates/kernel/storage/src/model/stamps.rs crates/kernel/storage/src/state/import.rs crates/kernel/storage/src/state/lock.rs crates… (159 more characters)

Another git process seems to be running in this repository, e.g.
an editor opened by 'git commit'. Please make sure all processes
are terminated then try again. If it still fails, a git process
may have crashed in this repository earlier:
remove the file manually to continue.
