## MODIFIED Requirements

### Requirement: Repository state reads
`osq-kernel-vcs` SHALL hold the `Vcs` trait, the read half of osq's
version-control port, and `GitVcs` SHALL implement it with the git
arguments and parsing of TypeScript's `GitVcs`. Each read takes `&self`
and returns `Result<_, VcsError>`; an error comes only from "Git command".
"Trimmed" means leading and trailing whitespace removed, and "empty"
means an empty list, `None` or `false`.

- `root()` gives `Option<PathBuf>`: `rev-parse --show-toplevel`; `None`
  when it fails or its trimmed output is empty, else that path made
  canonical, or the trimmed output as it is when it cannot be.
- `head()` gives `Head { sha, branch }`, both `Option<String>`: `sha` is
  the trimmed output of `rev-parse --verify --quiet HEAD`, run first, and
  `branch` that of `symbolic-ref --quiet --short HEAD`; each is `None` when
  its command fails or its trimmed output is empty.
- `status()` gives `Vec<StatusEntry>`, each with `code: String`,
  `path: String` and `from: Option<String>`: `status --porcelain=v1 -z
  --untracked-files=all`, split on NUL. A field shorter than four
  characters is passed over; otherwise its first two characters are the
  code and the rest after the third is the path. When the code holds `R`
  or `C`, the next field is consumed as `from`, which is `None` when it is
  missing or empty. Empty when the command fails.
- `config_value(key)` gives `Option<String>`: the trimmed output of
  `config --get <key>`; `None` when it fails or that is empty.
- `default_branch(fallback)` gives `String`: the trimmed output of
  `symbolic-ref --quiet --short refs/remotes/origin/HEAD` without its
  `origin/` prefix, when the command succeeds and the output starts with
  `origin/` and has more after it; else `fallback`. It never contacts a
  remote.
- `show(rev, path)` gives `Option<String>`: the untrimmed output of
  `show <rev>:<path>`; `None` when it fails.
- `path_exists(rev, path)` gives `bool`: whether `cat-file -e
  <rev>:<path>` succeeds.
- `list_folder(rev, path)` gives `Vec<String>`: the names directly in that
  folder, from `ls-tree -z --name-only <rev>:<path>` split on NUL without
  empty names, in git's order; an empty path is the commit's root. Empty when
  the command fails, as it does for a file and for a path or commit that is
  not there.
- `list_branches(prefix)` gives `Vec<String>`: the non-empty trimmed lines
  of `branch --list --format=%(refname:short) <prefix>*`, in git's order;
  empty when it fails.
- `worktree_list()` gives `Vec<Worktree>`, each with `path: String`,
  `branch: Option<String>` and `head: Option<String>`: the trimmed lines of
  `worktree list --porcelain`. A `worktree <path>` line ends any open entry
  and opens one; `HEAD <sha>` sets its `head`; `branch <ref>` sets its
  `branch`, without a leading `refs/heads/`; an empty line ends it; other
  lines change nothing; the open entry ends with the output. Empty when the
  command fails.

Tests build each repository below in a scratch folder under
`CARGO_TARGET_TMPDIR`, made canonical, with commits made by running `git`
with `GIT_CONFIG_GLOBAL` set to `/dev/null`, `GIT_CONFIG_NOSYSTEM` set to
`1`, `GIT_CEILING_DIRECTORIES` set to the scratch folder, `maintenance.auto`
off, and fixed author and committer names, emails and dates. The `GitVcs`
under test gets the same four settings through `with_env`, so no global or
system git config is read and no network is used. "The repository" is the
repository's canonical directory, and "the commit `<name>`" is the commit
`git rev-parse` names for the branch or commit made with that message.

#### Scenario: State of the read repository
- **WHEN** the reads below run on a repository made with `git init -b main`, holding one commit `base` with `a.txt` (`one\n`) and `notes/b.md` (`# b\n`); branches `osq/one`, `osq/two` and `other` at `base`; `refs/remotes/origin/trunk` at `base` and `refs/remotes/origin/HEAD` a symbolic ref to it; the config `osq.example` set to `yes`; a worktree beside the repository named after it plus `-one` on `osq/one` and one plus `-detached` detached at `base`; and, not committed, `two\n` appended to `a.txt`, `notes/b.md` moved to `notes/c.md` with `git mv`, and new untracked files `new/ü.txt` and `z`
- **THEN** each read returns the row's answer:

| Read | Answer |
|---|---|
| `root()` | the repository |
| `head()` | `sha` the commit `base`, `branch` `main` |
| `status()` | (` M`, `a.txt`, `None`), (`R `, `notes/c.md`, `notes/b.md`), (`??`, `new/ü.txt`, `None`), (`??`, `z`, `None`) |
| `config_value("osq.example")` | `yes` |
| `config_value("osq.missing")` | `None` |
| `default_branch("main")` | `trunk` |
| `show("HEAD", "a.txt")` | `one\n` |
| `show("HEAD", "missing.txt")` | `None` |
| `show("nope", "a.txt")` | `None` |
| `path_exists("HEAD", "notes")` | `true` |
| `path_exists("HEAD", "notes/b.md")` | `true` |
| `path_exists("HEAD", "missing")` | `false` |
| `path_exists("nope", "a.txt")` | `false` |
| `list_folder("HEAD", "")` | `a.txt`, `notes` |
| `list_folder("HEAD", "notes")` | `b.md` |
| `list_folder("HEAD", "missing")` | none |
| `list_folder("HEAD", "a.txt")` | none |
| `list_folder("nope", "notes")` | none |
| `list_branches("osq/")` | `osq/one`, `osq/two` |
| `list_branches("none/")` | none |
| `worktree_list()` | (the repository, `main`, the commit `base`), (the `-detached` worktree, `None`, the commit `base`), (the `-one` worktree, `osq/one`, the commit `base`) |

#### Scenario: Unborn repository
- **WHEN** the reads below run on a repository made with `git init -b main` and nothing else
- **THEN** each read returns the row's answer:

| Read | Answer |
|---|---|
| `head()` | `sha` `None`, `branch` `main` |
| `status()` | none |
| `show("HEAD", "a.txt")` | `None` |
| `default_branch("main")` | `main` |
| `list_branches("")` | none |
| `worktree_list()` | (the repository, `main`, `0000000000000000000000000000000000000000`) |

#### Scenario: Directory outside any repository
- **WHEN** the reads below run on an empty directory in the scratch folder that no repository holds
- **THEN** each read returns the row's answer:

| Read | Answer |
|---|---|
| `root()` | `None` |
| `head()` | `sha` `None`, `branch` `None` |
| `status()` | none |
| `config_value("osq.example")` | `None` |
| `default_branch("main")` | `main` |
| `path_exists("HEAD", "a.txt")` | `false` |
| `list_folder("HEAD", "")` | none |
| `list_branches("")` | none |
| `worktree_list()` | none |
