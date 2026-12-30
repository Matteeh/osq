## ADDED Requirements

### Requirement: Notices at approval
When a change is approved and rust-specs "Approval notices" gives it a red or
amber notice, `approve` SHALL print its "Notice lines" before the lines it
prints otherwise, on every way to approve. The notices are read before the
approval changes anything, from the change's folder, the root or worktree it
lies in, and the config's `notices`. With only grey notices, or none, the output
SHALL NOT change. A notice never refuses an approval, and a refusal prints none.

#### Scenario: Notices before the approval
- **WHEN** `approve` runs with the query `1` on a root whose valid change `001-a` has one task with the row's scope and, where the row says so, the notice setting `rulePaths = ["prompts/**"]` or the assumption `It is fast.`
- **THEN** the output is the row's lines, then `Approved 001 (001-a)`, a newline, `  Hash: <seal>` and a newline:

| Scope | Set | Lines before |
|---|---|---|
| `AGENTS.md` | nothing | `Notices:` and `  RED scope reaches osq's rules — task 1: AGENTS.md` |
| `prompts/a.txt` | nothing | none |
| `prompts/a.txt` | the setting | `Notices:` and `  RED scope reaches osq's rules — task 1: prompts/a.txt` |
| `src/a.ts` | the setting and the assumption | none |
