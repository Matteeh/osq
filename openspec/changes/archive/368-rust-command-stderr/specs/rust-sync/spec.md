## ADDED Requirements

### Requirement: Sync progress line
`sync_change_reporting(request, paths, report)` SHALL sync exactly as
`sync_change_taking_default(request, paths)` does, and SHALL call
`report(&str)` once with TypeScript's progress line when a sync goes past
its checks, before it merges: after the default branch is found not to be
an ancestor of the worktree's HEAD, after the requirements check, and after
the tasks to re-verify are picked. A sync that is already up to date, or
that stops at its checks, SHALL not report. `sync_change` and
`sync_change_taking_default` SHALL report nothing.

The line SHALL be `<default branch> has <n> new <commit|commits>; merging
into osq/<folder><suffix>`, with `commit` when `<n>` is 1, where `<n>` is
the number of commits the default branch has that the worktree's HEAD
lacks. `<suffix>` SHALL be empty when the request's `options.verify` is
false; else, for an archived change, ` and running verify: <verify>` when
its proposal's verify is not empty, else empty; else, for an active change,
` and re-running verify for tasks <ids>` with the picked task ids joined by
`, ` when there are any, else empty.

#### Scenario: Progress lines
- **WHEN** a test runs `sync_change_reporting` with a recording `report` on a scratch repository whose change has one task with a `done` marker and the verify `node verify.cjs`, and whose default branch `main` gained the row's commits
- **THEN** `report` was called with exactly the row's lines:

| Change | Commits on `main` | Verify | Lines |
|---|---|---|---|
| archived `001-orders` | 1 | on | `main has 1 new commit; merging into osq/001-orders and running verify: node verify.cjs` |
| archived `001-orders` | 2 | on | `main has 2 new commits; merging into osq/001-orders and running verify: node verify.cjs` |
| archived `001-orders` | 1 | off | `main has 1 new commit; merging into osq/001-orders` |
| active `001-orders` | 1 | on | `main has 1 new commit; merging into osq/001-orders and re-running verify for tasks 1` |
| archived `001-orders` | 0, already merged | on | none |

#### Scenario: Reported before a stop
- **WHEN** a test runs `sync_change_reporting` with a recording `report` on a scratch repository whose archived change `001-orders` and default branch `main` both changed `src/one.txt`, which the change's one task owns
- **THEN** it returns a `sync_conflict` stop, and `report` was called once, with `main has 1 new commit; merging into osq/001-orders and running verify: node verify.cjs`
