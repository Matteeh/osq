## MODIFIED Requirements

### Requirement: Doctor pi checks
`doctor` SHALL print, in this order, the check lines TypeScript's
`osq doctor` prints for the configuration and the executor's harness, each
as `[ok] <name>: <message>`, `[warn] <name>: <message>` or
`[fail] <name>: <message>`: the `config` line below, the harness lines
rust-doctor "Doctor harness checks" gives for the executor's harness,
which for `pi` are the lines 2 to 4 below, and, when `osq.toml` loaded,
the `harness-containment` line from "Doctor harness checks". After them it
SHALL print, in this order, the `managed-blocks` line from "Doctor managed
blocks", the `decisions` line from "Doctor decisions" when that
requirement gives one, the change lines from "Doctor change checks", the
git lines from "Doctor git checks", the `languages` line from "Doctor
languages" and the `planning-prices` line from "Doctor planning prices"
when they give one, and the lines from "Doctor validator checks".
TypeScript's `validator` line, which checks the version of the OpenSpec
CLI, has no Rust counterpart, since Rust never runs that CLI (ADR 026).

1. `config`: rust-config `load_config` on the root. On an error it is
   `[fail] config: failed to load: <the ConfigError's display>`, and every
   later check uses `Config::default()`, as TypeScript falls back to its
   default config: the harness lines of its executor harness `agy`
   follow, and no `harness-containment` line does. Otherwise it is
   `[ok] config: loaded (harness: <the executor harness's name>)`.
2. `harness`: the program is rust-harnesses `resolve_pi_binary` with
   `pi.bin` and the process environment. `doctor` runs `<bin> --version`
   through `run_process` in the root, with the process environment,
   `timeouts.harnessPreflightSeconds` as its timeout and
   `timeouts.harnessKillGracePeriodMs` as its kill grace. The version text
   is, as TypeScript's `probeVersion` reads it, the stdout lines joined by
   `\n` when there is any, else the stderr text, trimmed, then its first
   line trimmed. When the run cannot start, times out or exits other than
   0 the line is `[fail] harness: binary unavailable: <bin> (<reason>)`,
   the reason being the start error's display, `timed out`, or
   `exited with code <code>`, and no other pi line follows. Otherwise it is
   `[ok] harness: <bin> <version text>`, trimmed at the end.
3. `harness-version`: `assess_pi_version` on the version text and the
   tested range `>=0.87.0 <0.88.0`, TypeScript's `PI_TESTED_RANGE`.
   Inside the range it is
   `[ok] harness-version: Pi <version> (tested >=0.87.0 <0.88.0)`;
   outside it is `[warn] harness-version: <the assessment's warning>`.
4. `harness-auth`, only when `pi.provider` is set: `preflight_pi` with the
   program, the provider, the root, the process environment, both
   timeouts above and the tested range. On success it is
   `[ok] harness-auth: <provider> credentials ready`. On
   `PiPreflightError::Credentials` it is
   `[fail] harness-auth: <provider> credentials not ready: <detail>`, and
   on any other error
   `[fail] harness-auth: <provider> credentials not ready: <the error's display>`.

When no line starts `[fail]`, `doctor` SHALL return the lines, each
followed by a newline, as its output. Otherwise it SHALL fail with
`FeatureError::failed` with the command `doctor` and the lines joined by
newlines as the message, so the CLI prints them after `doctor failed: `
on stderr and exits 1. `doctor` writes no file.

The fake pi the doctor tests run,
`crates/features/doctor/tests/fixtures/fake-pi/doctor.sh`, SHALL be
committed executable and run in place by its absolute path, never copied
or written by a test. It reads its behaviour from files in its working
directory, since a test cannot set the process environment. The doctor
tests also run it as the program of the other harnesses, which all probe
`--version` the same way.

#### Scenario: Doctor checks with a fake pi
- **WHEN** `doctor` runs with no arguments on a new scratch root that `git init` made a repository. The root holds the managed files that "Doctor managed blocks" names, the row's `osq.toml`, and the row's files, each written with a trailing newline. `<fake>` stands for the absolute path of `crates/features/doctor/tests/fixtures/fake-pi/doctor.sh`. `<pi>` stands for `[ok] harness-containment: nothing confines the agent: no permission prompts, no sandbox, open network`. `<healthy>` stands for `[ok] managed-blocks: managed blocks valid\n[ok] locks: no orphaned locks\n[ok] archives: all archives valid\n[ok] done-markers: all done markers verified\n<git>`, where `<git>` is `[ok] git: ` followed by the first line of what `git --version` prints, trimmed, then the `<form>` suffix that "Doctor git checks" gives for that version. For `--version` the fake exits 1 when `fake-pi-version-once` and `fake-pi-version-ran` both exist. Otherwise it creates `fake-pi-version-ran` when `fake-pi-version-once` exists, sleeps 10 seconds when `fake-pi-version-wait` exists, prints `fake-pi-version` to stdout and `fake-pi-version-stderr` to stderr when each exists, and exits with the code in `fake-pi-version-exit`, else 0. For `auth` it prints `fake-pi-auth` when it exists and exits with the code in `fake-pi-auth-exit`, else 0
- **THEN** each run returns the row's result, written with `\n` escapes, in under 5 seconds, where an output is `Ok` and a message is a `Failed` error for the command `doctor`:

| osq.toml | Files | Result |
|---|---|---|
| `[executor]\nharness = "mock"` | none | output `[ok] config: loaded (harness: mock)\n[ok] harness: no external executable required\n[ok] harness-containment: no agent process\n<healthy>\n` |
| `[executor]\nharness = "pi"\n\n[pi]\nbin = "<fake>"` | `fake-pi-version` `0.87.1` | output `[ok] config: loaded (harness: pi)\n[ok] harness: <fake> 0.87.1\n[ok] harness-version: Pi 0.87.1 (tested >=0.87.0 <0.88.0)\n<pi>\n<healthy>\n` |
| `[executor]\nharness = "pi"\n\n[pi]\nbin = "<fake>"` | `fake-pi-version` `0.90.0` | output `[ok] config: loaded (harness: pi)\n[ok] harness: <fake> 0.90.0\n[warn] harness-version: Pi 0.90.0 is outside the tested range >=0.87.0 <0.88.0\n<pi>\n<healthy>\n` |
| `[executor]\nharness = "pi"\n\n[pi]\nbin = "<fake>"` | `fake-pi-version-stderr` `0.87.2` | output `[ok] config: loaded (harness: pi)\n[ok] harness: <fake> 0.87.2\n[ok] harness-version: Pi 0.87.2 (tested >=0.87.0 <0.88.0)\n<pi>\n<healthy>\n` |
| `[executor]\nharness = "pi"\n\n[pi]\nbin = "<fake>"` | none | output `[ok] config: loaded (harness: pi)\n[ok] harness: <fake>\n[warn] harness-version: Pi version "" is outside the tested range >=0.87.0 <0.88.0\n<pi>\n<healthy>\n` |
| `[executor]\nharness = "pi"\n\n[pi]\nbin = "<fake>"` | `fake-pi-version` `0.87.1`, `fake-pi-version-exit` `2` | message `[ok] config: loaded (harness: pi)\n[fail] harness: binary unavailable: <fake> (exited with code 2)\n<pi>\n<healthy>` |
| `[executor]\nharness = "pi"\n\n[pi]\nbin = "/nonexistent/pi"` | none | message `[ok] config: loaded (harness: pi)\n[fail] harness: binary unavailable: /nonexistent/pi (cannot start /nonexistent/pi: No such file or directory (os error 2))\n<pi>\n<healthy>` |
| `[executor]\nharness = "pi"\n\n[pi]\nbin = "<fake>"\n\n[timeouts]\nharnessPreflightSeconds = 1` | `fake-pi-version-wait` empty | message `[ok] config: loaded (harness: pi)\n[fail] harness: binary unavailable: <fake> (timed out)\n<pi>\n<healthy>` |
| `[executor]\nharness = "pi"\n\n[pi]\nbin = "<fake>"\nprovider = "deepseek"` | `fake-pi-version` `0.87.1`, `fake-pi-auth` `{"status":"ready","provider":"deepseek"}` | output `[ok] config: loaded (harness: pi)\n[ok] harness: <fake> 0.87.1\n[ok] harness-version: Pi 0.87.1 (tested >=0.87.0 <0.88.0)\n[ok] harness-auth: deepseek credentials ready\n<pi>\n<healthy>\n` |
| `[executor]\nharness = "pi"\n\n[pi]\nbin = "<fake>"\nprovider = "deepseek"` | `fake-pi-version` `0.87.1`, `fake-pi-auth` `{"status":"missing","reason":"No API key found for deepseek"}`, `fake-pi-auth-exit` `1` | message `[ok] config: loaded (harness: pi)\n[ok] harness: <fake> 0.87.1\n[ok] harness-version: Pi 0.87.1 (tested >=0.87.0 <0.88.0)\n[fail] harness-auth: deepseek credentials not ready: No API key found for deepseek\n<pi>\n<healthy>` |
| `[executor]\nharness = "pi"\n\n[pi]\nbin = "<fake>"\nprovider = "deepseek"` | `fake-pi-version` `0.90.0`, `fake-pi-auth-exit` `3` | message `[ok] config: loaded (harness: pi)\n[ok] harness: <fake> 0.90.0\n[warn] harness-version: Pi 0.90.0 is outside the tested range >=0.87.0 <0.88.0\n[fail] harness-auth: deepseek credentials not ready: pi auth check exited with code 3\n<pi>\n<healthy>` |
| `[executor]\nharness = "pi"\n\n[pi]\nbin = "<fake>"\nprovider = "deepseek"` | `fake-pi-version` `0.87.1`, `fake-pi-version-once` empty | message `[ok] config: loaded (harness: pi)\n[ok] harness: <fake> 0.87.1\n[ok] harness-version: Pi 0.87.1 (tested >=0.87.0 <0.88.0)\n[fail] harness-auth: deepseek credentials not ready: Pi binary not found or failed: <fake>\n<pi>\n<healthy>` |

#### Scenario: Doctor fake pi runs in place
- **WHEN** a test reads the mode of `crates/features/doctor/tests/fixtures/fake-pi/doctor.sh`
- **THEN** the mode has the owner, group and other execute bits set

### Requirement: Doctor change checks
After its `decisions` line, or its `managed-blocks` line when there is no
`decisions` line, `doctor` SHALL print three lines, as TypeScript's
`checkLocks`, `checkArchives` and `checkDoneMarkers` print them, whatever
the lines before them hold. The checks read the project's change folders
through the storage read model only (ADR 022), with the config `doctor`
loaded, or `Config::default()` when it failed to load.

The checks first take the root's real path, from `std::fs::canonicalize`,
or the root as given when that fails, and list its change folders:

- With `vcs.enabled`, a `GitVcs` on that path with the config's timeouts
  whose `root()` is a repository: rust-storage `list_tree_changes` over
  `change_trees(<path>, <the worktrees of worktree_list as candidates>,
  <the folders directly under rust-vcs stacked_root(vcs config, repo root,
  $HOME)>)`, as the inbox reads them, with no stacked folders when `HOME`
  is unset or that folder cannot be read.
- Otherwise, or when any git call fails: rust-storage `list_changes` on
  that path.

Each listed folder's files come from rust-storage `read_change_files`, and
every path printed is relative to that real path as Node's
`path.relative` writes it: the shared leading components dropped, one `..`
for each component of the root left, then the rest of the file's path,
joined by `/`.

1. `locks`: every lock of every active folder, in listing order, whose
   pid is `None`, below 1, or names no `/proc/<pid>` entry is orphaned.
   With none it is `[ok] locks: no orphaned locks`, otherwise
   `[fail] locks: orphaned lock(s): <paths joined by ", ">`.
2. `archives`: every archived folder whose files lack a proposal or lack
   tasks is invalid. With none it is `[ok] archives: all archives valid`,
   otherwise `[fail] archives: invalid archive(s): <folder paths joined by ", ">`.
3. `done-markers`: every done marker of every active folder that is not
   verified. With none it is
   `[ok] done-markers: all done markers verified`, otherwise
   `[fail] done-markers: unverified done marker placed by hand: <paths joined by ", ">`.

Rejected folders are never checked.

#### Scenario: Doctor change lines
- **WHEN** `doctor` runs with no arguments on a new scratch root that `git init` made a repository, holding the managed files that "Doctor managed blocks" names, an `osq.toml` of `[executor]\nharness = "mock"`, and the row's files under `openspec/changes/`. `<dead>` stands for the lock text `{"pid":2147483647,"startedAt":1}` and `<live>` for `{"pid":<the test process's pid>,"startedAt":1}`. `<config>` stands for `[ok] config: loaded (harness: mock)\n[ok] harness: no external executable required\n[ok] harness-containment: no agent process\n[ok] managed-blocks: managed blocks valid`, and `<git>` for `[ok] git: ` followed by the first line of what `git --version` prints, trimmed, then the `<form>` suffix that "Doctor git checks" gives for that version. Each `.md` file of an archived or rejected folder is written as `x`
- **THEN** it returns the row's result, written with `\n` escapes, where an output is `Ok` and a message is a `Failed` error for the command `doctor`:

| Files | Result |
|---|---|
| none | output `<config>\n[ok] locks: no orphaned locks\n[ok] archives: all archives valid\n[ok] done-markers: all done markers verified\n<git>\n` |
| `001-a/.run/running/1.pid` `<live>` | output `<config>\n[ok] locks: no orphaned locks\n[ok] archives: all archives valid\n[ok] done-markers: all done markers verified\n<git>\n` |
| `001-a/.run/running/1.pid` `<dead>`, `001-a/.run/locks/2.pid` `not json`, `001-a/.run/running/notes.txt` `<dead>`, `002-b/.run/running/1.pid` `{"pid":0}`, `archive/003-c/proposal.md`, `archive/003-c/tasks.md`, `archive/003-c/.run/running/1.pid` `<dead>`, `rejected/004-d/.run/running/1.pid` `<dead>` | message `<config>\n[fail] locks: orphaned lock(s): openspec/changes/001-a/.run/running/1.pid, openspec/changes/001-a/.run/locks/2.pid, openspec/changes/002-b/.run/running/1.pid\n[ok] archives: all archives valid\n[ok] done-markers: all done markers verified\n<git>` |
| `archive/002-b/proposal.md`, `archive/003-c/spec.md`, `archive/003-c/tasks/1.md`, `archive/004-d/tasks.md`, `rejected/005-e/x.md` | message `<config>\n[ok] locks: no orphaned locks\n[fail] archives: invalid archive(s): openspec/changes/archive/002-b, openspec/changes/archive/004-d\n[ok] done-markers: all done markers verified\n<git>` |
| `001-a/.run/done/1.md` `---\nscope_hash: abc\n---\n`, `001-a/.run/done/2.md` `done\n`, `001-a/.run/done/3.md` `---\nmanual: true\nreason: checked by hand\n---\n`, `archive/002-b/proposal.md`, `archive/002-b/tasks.md`, `archive/002-b/.run/done/1.md` `done\n` | message `<config>\n[ok] locks: no orphaned locks\n[ok] archives: all archives valid\n[fail] done-markers: unverified done marker placed by hand: openspec/changes/001-a/.run/done/2.md\n<git>` |

#### Scenario: Doctor reads every worktree
- **WHEN** `doctor` runs on a scratch git repository `<scratch>/repo` with one commit on `main`, the managed files that "Doctor managed blocks" names, and an `osq.toml` of `[executor]\nharness = "mock"\n\n[vcs]\nenabled = true\nauthor = "osq <osq@example.com>"\nworktreeRoot = "<scratch>/worktrees"\n`. A worktree `<scratch>/worktrees/002-run`, added on the new branch `osq/002-run`, holds `openspec/changes/002-run/.run/approved` and `openspec/changes/002-run/.run/running/1.pid` as `{"pid":2147483647,"startedAt":1}`, and the checkout holds `openspec/changes/002-run/.run/running/1.pid` with the same text
- **THEN** it fails for the command `doctor` with the message `[ok] config: loaded (harness: mock)\n[ok] harness: no external executable required\n[ok] harness-containment: no agent process\n[ok] managed-blocks: managed blocks valid\n[fail] locks: orphaned lock(s): ../worktrees/002-run/openspec/changes/002-run/.run/running/1.pid\n[ok] archives: all archives valid\n[ok] done-markers: all done markers verified\n<git>\n[warn] gitattributes: .gitattributes has no current osq line endings block; run osq init`, with `<git>` as in "Doctor change lines"

### Requirement: Doctor git checks
After its change lines, `doctor` SHALL print the git lines TypeScript's
`checkGit` prints. None of them fails. Each is `[ok]` or `[warn]`, so
none changes whether `doctor` fails.

Before any line, when `osq.toml` loads, `doctor` SHALL call rust-vcs
`project_git_root` on the root and fail with the `NestedRoot`'s display
when it gives one, as rust-vcs "Project root check" says and as
TypeScript's doctor fails on a `NestedRootError`. So case 3 below prints
only with `vcs.enabled` off.

`doctor` asks a `GitVcs` on the root, with the config's timeouts, through
rust-vcs's reads. The first matching case gives the `git` line:

1. `version()` gives an error or `None`: `[warn] git: git not found; git checks off`.
2. `root()` gives an error or `None`: `[warn] git: not a git repository; git checks off`.
3. `root()` differs from the root's real path, from `std::fs::canonicalize` or the root as given when that fails: `[warn] git: not the repository root; git checks off`.
4. Otherwise: `[ok] git: <the version><form>`, where `<form>` is `; trial merges use git merge-tree --write-tree` when rust-vcs `trial_merge_form` gives the write-tree form for the version, else `; trial merges use the older git merge-tree form`, as TypeScript's `checkGit` prints.

Only in case 4 and with `vcs.enabled`, these warnings follow, each only
when it applies, in this order:

1. `vcs-prepare`: when `vcs.prepare` is unset, the lockfiles that exist at the root, in the order `pnpm-lock.yaml`, `package-lock.json`, `yarn.lock`, `bun.lock` and `bun.lockb`. With any, it is `[warn] vcs-prepare: <lockfiles joined by ", "> found without vcs.prepare; set vcs.prepare to the install command`.
2. `git-hooks`: the names `hook_names()` gives that are `pre-commit`, `prepare-commit-msg`, `commit-msg` or `post-commit`, in its order. With any, it is `[warn] git-hooks: active commit hooks: <names joined by ", ">; check each runs unattended and leaves the tree as verified`. A read error counts as no hooks.
3. `git-signing`: when `config_value("commit.gpgsign")`, lowercased, is `true`, `1`, `yes` or `on`, it is `[warn] git-signing: commit.gpgsign is true; check signing runs without a prompt`. A read error counts as unset.
4. `gitattributes`: when the root's `.gitattributes` cannot be read as text or does not contain `# OSQ:GITATTRIBUTES:START\n* text=auto\n# OSQ:GITATTRIBUTES:END`, it is `[warn] gitattributes: .gitattributes has no current osq line endings block; run osq init`.
5. `git-line-endings`: the entries of `line_endings()` whose index is `crlf` or `mixed`, in its order. With a count of them, the first `limits.maxListedLineEndings` of their paths joined by `, ` are the names. When more are left than are named, ` and <the number left> more` follows the names. The line is `[warn] git-line-endings: <count> tracked file has CRLF or mixed line endings: <names>; run git add --renormalize . and commit` for one, and the same with `tracked files have` for more than one. A read error counts as no entries.

Last, whatever the cases above, comes `git-env`. It names the variables
among `GIT_DIR`, `GIT_INDEX_FILE` and `GIT_WORK_TREE`, in that order, that
are set to a non-empty value in the process environment. With one it is
`[warn] git-env: <name> is set; osq's own git reads ignore it while verify commands and hooks do not`.
With more it is
`[warn] git-env: <names joined by " and "> are set; osq's own git reads ignore them while verify commands and hooks do not`.

The git scenarios run `doctor` in a child process of the test binary, as
the show feature's land tests run theirs. The child's environment sets
`GIT_CONFIG_GLOBAL` to `/dev/null`, `GIT_CONFIG_NOSYSTEM` to `1` and
`GIT_CEILING_DIRECTORIES` to the scratch folder, together with the row's
variables. The test builds each repository with the same three settings,
and each root holds the managed files that "Doctor managed blocks" names.

#### Scenario: Doctor git lines
- **WHEN** `doctor` runs with no arguments in the child, on the row's root with the row's `osq.toml` and the row's setup. `<git>` stands for `[ok] git: ` followed by the first line of what `git --version` prints, trimmed, then the `<form>` suffix that "Doctor git checks" gives for that version. `<vcs>` stands for `[vcs]\nenabled = true\nauthor = "osq <osq@example.com>"`. A repository is made with `git init -b main` and `core.autocrlf` set to `false`, and its listed files are committed
- **THEN** doctor returns an output or a failure message, and its lines after `[ok] done-markers: all done markers verified` are exactly the row's lines:

| Root | osq.toml | Setup | Lines |
|---|---|---|---|
| a folder no repository holds | none | none | `[warn] git: not a git repository; git checks off` |
| the folder `sub` of a repository | none | none | `[warn] git: not the repository root; git checks off` |
| a folder no repository holds | none | the child's `PATH` set to an empty folder | `[warn] git: git not found; git checks off` |
| a repository | none | `pnpm-lock.yaml` `x`, an executable `.git/hooks/pre-commit`, `commit.gpgsign` `true`, `c.txt` `a\r\n` committed | `<git>` |
| a repository | `<vcs>\n\n[limits]\nmaxListedLineEndings = 6` | `pnpm-lock.yaml` `x` and `yarn.lock` `x`; executable `.git/hooks/pre-commit`, `.git/hooks/commit-msg` and `.git/hooks/pre-push`, and a `.git/hooks/post-commit` with mode 644; `commit.gpgsign` `On`; no `.gitattributes`; `c1.txt` to `c7.txt`, each `a\r\n`, committed | `<git>`, `[warn] vcs-prepare: pnpm-lock.yaml, yarn.lock found without vcs.prepare; set vcs.prepare to the install command`, `[warn] git-hooks: active commit hooks: commit-msg, pre-commit; check each runs unattended and leaves the tree as verified`, `[warn] git-signing: commit.gpgsign is true; check signing runs without a prompt`, `[warn] gitattributes: .gitattributes has no current osq line endings block; run osq init`, `[warn] git-line-endings: 7 tracked files have CRLF or mixed line endings: c1.txt, c2.txt, c3.txt, c4.txt, c5.txt, c6.txt and 1 more; run git add --renormalize . and commit` |
| a repository | `<vcs>\nprepare = "pnpm install"` | `pnpm-lock.yaml` `x`; `commit.gpgsign` `false`; `l.txt` `a\n` and `m.txt` `a\r\nb\n` committed, then `.gitattributes` `# keep\n# OSQ:GITATTRIBUTES:START\n* text=auto\n# OSQ:GITATTRIBUTES:END\n` written | `<git>`, `[warn] git-line-endings: 1 tracked file has CRLF or mixed line endings: m.txt; run git add --renormalize . and commit` |
| a repository | `<vcs>` | `.gitattributes` `# OSQ:GITATTRIBUTES:START\n* text=auto\n# OSQ:GITATTRIBUTES:END\n` and `l.txt` `a\n` committed | `<git>` |

#### Scenario: Doctor git environment
- **WHEN** `doctor` runs with no arguments in the child on a folder no repository holds, with no `osq.toml`, the managed files, and the row's variables added to the child's environment
- **THEN** doctor returns an output or a failure message, and its lines after `[ok] done-markers: all done markers verified` are exactly the row's lines:

| Variables | Lines |
|---|---|
| `GIT_DIR` `/nowhere` | `[warn] git: not a git repository; git checks off`, `[warn] git-env: GIT_DIR is set; osq's own git reads ignore it while verify commands and hooks do not` |
| `GIT_DIR` empty, `GIT_INDEX_FILE` `x`, `GIT_WORK_TREE` `y` | `[warn] git: not a git repository; git checks off`, `[warn] git-env: GIT_INDEX_FILE and GIT_WORK_TREE are set; osq's own git reads ignore them while verify commands and hooks do not` |
