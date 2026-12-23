## ADDED Requirements

### Requirement: Prompt restored work
`RestoredWork`, exported from `osq-feature-run`'s root, SHALL hold
`patch: String`, the project-relative path of the patch a retry restored,
and `left_out: Vec<String>`, the paths it left out. `executor_prompt_restored(project_root, change, task, prior, restored: &RestoredWork)`
SHALL give `executor_prompt`'s text for the same arguments, with these
lines placed right after the prior context and before `Delta Specs:`:

- an empty line and `Restored Work:`;
- `- Patch: <patch>`;
- `- Left Out: <path>` for each of `left_out`, in its order;
- `- The working tree already holds the patch's changes to every path it does not leave out. Keep what serves the task, finish it within Scope, and change no left-out path.`

`executor_prompt` is unchanged.

#### Scenario: Restored work in the prompt
- **WHEN** a test builds `executor_prompt_restored` for the prompt fixture's change `002-bare`, task 1, a `PriorAttempt` of attempt 2 with the reason `scope_violation` and the output `other.txt`, and a `RestoredWork` of the patch `openspec/changes/002-bare/.run/dead/1.patch` and the left-out paths `other.txt` and `z.txt`
- **THEN** removing the five lines `Restored Work:` and the four after it, and the empty line before them, gives `executor_prompt` of the same change, task and `PriorAttempt`; and those five lines are `Restored Work:`, `- Patch: openspec/changes/002-bare/.run/dead/1.patch`, `- Left Out: other.txt`, `- Left Out: z.txt` and the note line, and the next line after them is empty and the one after that is `Delta Specs:`

### Requirement: Restore from the dead patch
When rust-config `retry.from_dead_patch` is true, a run of a task of a
change in an osq worktree SHALL start from its last dead attempt's work
when that attempt died only on the scope gate or the test gate. It does
so exactly when "Run attempts"'s retry context has an attempt over 1 and
the reason `scope_violation` or `undeclared_test_change`, and the
change's `.run/dead/<task>.patch` is a file that is not empty. The patch
is the one "Dead task commit" saved, which a retry keeps.

The restore SHALL happen after the before snapshot of "Run scope audit"
is written and before pi starts, and is not done for an adopted run:

1. rust-vcs `apply` of the patch's text, with the exclude
   `<change folder>/*`, the change folder relative to the tree's root
   with `/`, so the patch's dead records and result file stay as they
   are;
2. rust-core `audit_scope` of the changes between the before snapshot
   and a new snapshot, with the task's `scope`, `tests.modify` and the
   audit facts "Run scope audit" uses, gives the paths that would break
   the gate again;
3. rust-vcs `discard` of those paths, sorted, which are the left-out
   paths.

When `apply` fails, or no path of the patch is left after the discard,
`run` SHALL start pi with the attempt's usual prompt and the tree as the
failed step left it. Otherwise it SHALL start pi with
`executor_prompt_restored` of the attempt's `PriorAttempt` and a
`RestoredWork` of the patch's path relative to the tree's root and the
left-out paths. A failed `discard` fails the run with its display, as a
failed snapshot does.

The restored files are changes of this attempt, so the scope audit, the
verify, and the commit of "Verified task commit" treat them as the
executor's own. With the setting false, or in the checkout, a run does
as the other run requirements say.

#### Scenario: Retry from the dead patch
- **WHEN** a test builds the repository "Worktree run finds its tree" builds, with `[retry]` `fromDeadPatch` set to the row's value in its `osq.toml`, runs `run` with `1` and `1` once with a fake pi that writes the row's first files and the result file, then writes the retry `retry` event of attempt 2 with the row's reason and moves `.run/dead/1.md` to `.run/dead/1.1.md` as rust-retry does, and runs `run` again with a fake pi that saves its prompt outside the project, notes whether `src/a.txt` exists, and writes only the result file
- **THEN** the first run dies as the row's death, and the second run's outcome is the row's:

| `fromDeadPatch` | First files | Death | Retry reason | Second run |
|---|---|---|---|---|
| true | `src/a.txt` (`a\n`), `other.txt` | `scope_violation` | `scope_violation` | `src/a.txt` exists when pi starts; the task is done; `other.txt` does not exist; the prompt is `executor_prompt_restored` with the patch `openspec/changes/001-a/.run/dead/1.patch` and the left-out path `other.txt`; and the done commit holds `src/a.txt` |
| true | `src/a.txt` (`a\n`), a changed `src/tests/old.rs` | `undeclared_test_change` | `undeclared_test_change` | `src/a.txt` exists when pi starts; the task is done; `src/tests/old.rs` is as committed; and the left-out path is `src/tests/old.rs` |
| false | `src/a.txt` (`a\n`), `other.txt` | `scope_violation` | `scope_violation` | `src/a.txt` does not exist when pi starts, the prompt is `executor_prompt`'s, and the task dies as `verify_red` |
| true | `src/a.txt` (`a\n`), `other.txt` | `scope_violation` | `verify_red` | `src/a.txt` does not exist when pi starts, the prompt is `executor_prompt`'s, and the task dies as `verify_red` |

#### Scenario: Dead patch that no longer fits
- **WHEN** a test runs the first row of "Retry from the dead patch", except that before the second run it commits `src/a.txt` holding `z\n` on the worktree's branch
- **THEN** `src/a.txt` holds `z\n` when pi starts, the prompt is `executor_prompt`'s, and the task is done
