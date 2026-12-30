## ADDED Requirements

### Requirement: Changed paths
The `Vcs` trait SHALL hold `changed_paths(from, to)`, which gives
`Option<Vec<String>>`: every path `to` changed since its merge base with
`from`, in git's order, a renamed file as both its old and its new path.
`GitVcs` SHALL read it, through "Git command", from the output of `diff
--name-only --no-renames -z <from>...<to>`, split on NUL. It is `None` when the
command fails, so when a ref is unknown or the two share no commit.

#### Scenario: Changed paths
- **WHEN** `changed_paths` runs on the repository of "Reads of the history repository", with a branch `renamed` one commit after `feature` that renames `bin.dat` to `ä b.dat`
- **THEN** each read returns the row's answer:

| Read | Answer |
|---|---|
| `changed_paths("main", "renamed")` | `a.txt`, `skip/s.txt`, `ä b.dat` |
| `changed_paths("renamed~1", "renamed")` | `bin.dat`, `ä b.dat` |
| `changed_paths("main", "main")` | no path |
| `changed_paths("main", "nope")` | `None` |
| `changed_paths("main", "lone")` | `None` |

With a program that cannot start, it returns `VcsError::Spawn` whose command is `/nonexistent/osq-missing-git -c core.quotepath=false diff --name-only --no-renames -z main...feature`.
