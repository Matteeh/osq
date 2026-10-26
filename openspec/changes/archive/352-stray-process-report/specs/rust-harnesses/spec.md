## ADDED Requirements

### Requirement: Process table
`read_processes(proc_root: &Path) -> Option<ProcessTable>` in
`osq-kernel-harnesses` SHALL read a Linux `/proc`-shaped folder. It returns
`None` when `proc_root` is not a folder or `<proc_root>/uptime` does not
read. Otherwise `ProcessTable { uptime_seconds, processes }` holds the
first number of `uptime`, and one `ProcessEntry { pid, ppid,
age_seconds, cwd, command, ignores_term }` per entry of `proc_root`
whose name is all ASCII digits, in pid order:

- `ppid` and the start time come from `<pid>/stat`, read after the last
  `)`: the second field is `ppid` and the twentieth is the start time in
  clock ticks; `age_seconds` is `uptime_seconds` less the start time
  divided by 100, floored at 0;
- `cwd` is the target of the `<pid>/cwd` link as text, with a trailing
  ` (deleted)` removed;
- `command` is `<pid>/cmdline` split at NUL bytes, empty parts dropped,
  joined by single spaces;
- `ignores_term` is whether bit 14 (SIGTERM) is set in the hexadecimal
  `SigIgn:` value of `<pid>/status`.

An entry whose `stat` or `cwd` does not read, whose `stat` does not parse,
or whose `command` is empty is left out.

#### Scenario: Reading a process table
- **WHEN** `read_processes` reads a scratch folder holding `uptime` `5000.25 100.00\n` and, for pid 42, `stat` `42 (sh (x)) S 1 42 42 0 -1 4194304 0 0 0 0 0 0 0 0 20 0 1 0 100000 0 0`, `cmdline` `sh\0-c\0trap '' TERM; sleep 9\0`, `status` `Name:\tsh\nSigIgn:\t0000000000004000\n`, and a `cwd` link to `/tmp/osq-a (deleted)`, and for pid 7 only a `stat`, plus a folder `self`
- **THEN** it returns uptime 5000.25 and one process: pid 42, ppid 1, age 4000, cwd `/tmp/osq-a`, command `sh -c trap '' TERM; sleep 9`, ignoring TERM

#### Scenario: No process table
- **WHEN** `read_processes` reads a path that does not exist, and a folder without `uptime`
- **THEN** it returns `None` for each

### Requirement: Stray processes
`find_strays(table: &ProcessTable, rules: &StrayRules) -> Vec<Stray>` SHALL
be pure and return, in pid order, every process that osq started and that
outlived its run. `StrayRules::for_project(project_root, worktree_root,
home, temp_dir, recorded: BTreeSet<u64>, stale_seconds)` builds the rules:
`worktree_root` is the `vcs.worktreeRoot` setting, a leading `~/` replaced
by `home` and a relative path joined to `project_root`. A process is a
stray when all of these hold:

1. its `cwd`, compared by path components, is the worktree root or below
   it, is `<project_root>/target/tmp` or below it, is
   `<project_root>/openspec/changes` or below it, or is below `temp_dir`
   in a folder whose name starts with `osq-`;
2. its `age_seconds` is at least `stale_seconds`;
3. neither its pid nor any ancestor's is in `recorded`, where the
   ancestors are found by following `ppid` through the table until a pid
   of 0 or 1, a pid the table lacks, or a pid already seen.

A `Stray` holds the process's `pid`, `age_seconds`, `cwd`, `command` and
`ignores_term`.

#### Scenario: Which processes are strays
- **WHEN** `find_strays` runs with the project root `/p`, the worktree root setting `~/.osq/worktrees`, home `/h`, temp folder `/tmp`, recorded pids `{10}`, a stale age of 2700 seconds, and a table holding each row's process alone, plus pid 10 with ppid 1 and cwd `/p`
- **THEN** the row's process is a stray or not as given:

| Process | Stray |
|---|---|
| pid 20, ppid 1, age 2700, cwd `/h/.osq/worktrees/001-a` | yes |
| pid 20, ppid 1, age 9000, cwd `/p/target/tmp/verify_command/term-3` | yes |
| pid 20, ppid 1, age 9000, cwd `/p/openspec/changes/002-b` | yes |
| pid 20, ppid 1, age 9000, cwd `/tmp/osq-run-x/sub` | yes |
| pid 20, ppid 1, age 2699, cwd `/h/.osq/worktrees/001-a` | no |
| pid 20, ppid 10, age 9000, cwd `/h/.osq/worktrees/001-a` | no |
| pid 10, ppid 1, age 9000, cwd `/h/.osq/worktrees/001-a` | no |
| pid 20, ppid 1, age 9000, cwd `/p` | no |
| pid 20, ppid 1, age 9000, cwd `/p/src` | no |
| pid 20, ppid 1, age 9000, cwd `/tmp/other` | no |
| pid 20, ppid 1, age 9000, cwd `/tmp` | no |
| pid 20, ppid 1, age 9000, cwd `/h/.osq/worktrees-old` | no |

#### Scenario: A stray's child and a task's grandchild
- **WHEN** the table holds pid 10 (ppid 1, cwd `/p`), pid 30 (ppid 10, cwd `/p/target/tmp/a`), pid 31 (ppid 30, cwd `/p/target/tmp/a`), pid 40 (ppid 1, cwd `/p/target/tmp/b`) and pid 41 (ppid 40, cwd `/p/target/tmp/b`), all aged 9000, with the rules of "Which processes are strays"
- **THEN** `find_strays` returns pids 40 and 41, in that order

### Requirement: Stray check text
`StrayCheck`, an enum of `NotRun { proc_root: PathBuf }` and
`Found(Vec<Stray>)`, SHALL give the text doctor and the inbox print.
`stray_check(proc_root, rules)` returns `NotRun` when `read_processes`
returns `None`, else `Found` with `find_strays`. `doctor_line()` returns:

- for `NotRun`: `[warn] stray-processes: not run: <proc_root> is missing`;
- for `Found` with no stray: `None`;
- otherwise `[warn] stray-processes: <n> stray process: <entries>`, with
  `processes` for more than one, the entries joined by `; `, each
  `pid <pid>, <age>, <cwd>, <command> (kill <pid>)`, or `(kill -9 <pid>)`
  when the stray ignores TERM. `<command>` is cut to its first 60
  characters followed by `…` when it is longer. `<age>` is `<d>d <h>h`
  from one day on, `<h>h <m>m` from one hour on, and `<m>m` below.

`count()` returns the number of strays, 0 for `NotRun`.

#### Scenario: Stray check lines
- **WHEN** `doctor_line` runs on the row's check
- **THEN** it returns the row's line:

| Check | Line |
|---|---|
| `NotRun` for `/proc` | `[warn] stray-processes: not run: /proc is missing` |
| `Found` with no stray | none |
| `Found` with pid 9, age 237600, cwd `/tmp/osq-a`, command `sh -c trap '' TERM; echo started; for i in 1 2 3 4 5 6 7 8 9; do sleep 9; done`, ignoring TERM | `[warn] stray-processes: 1 stray process: pid 9, 2d 18h, /tmp/osq-a, sh -c trap '' TERM; echo started; for i in 1 2 3 4 5 6 7 8 9… (kill -9 9)` |
| `Found` with pid 9, age 3720, cwd `/w/1`, command `sleep 8`, and pid 12, age 59, cwd `/w/2`, command `cat` | `[warn] stray-processes: 2 stray processes: pid 9, 1h 2m, /w/1, sleep 8 (kill 9); pid 12, 0m, /w/2, cat (kill 12)` |
