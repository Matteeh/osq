## ADDED Requirements

### Requirement: Stack cut rule
`osq-core` SHALL decide what a stacked approval does next as TypeScript's
`decideStackCut` does, with no IO. These items SHALL be public and exported
from the crate root, each deriving `Debug`, `Clone`, `PartialEq` and `Eq`:

- `StackedOnLine`, holding `folder: String`, `hash: String` and `overlap: Option<Vec<String>>`, the shared capabilities of an overlap line.
- `DependencyState`, an enum: `Landed`, `Approved(String)` and `Archived(String)`, each holding the approved hash, and `Unapproved`.
- `StackCut`, an enum: `Wait`, `Halt { reason: RegressionReason, detail: String }` and `Cut { base: String }`.

`parse_stacked_on(text: &str) -> Vec<StackedOnLine>` SHALL read a
`.run/stacked-on` file as TypeScript's `parseStackedOn` does: each line,
trimmed and split on runs of whitespace, gives a line when it has at least
two words, the folder and the hash; it is an overlap line when its third
word is `overlap` and a fourth word exists, whose `,`-separated non-empty
parts are the capabilities.

`stack_archive_checks(lines: &[StackedOnLine], states: &[DependencyState]) -> Vec<(String, String)>`
SHALL give, for the lines the rule keeps, each pair of an `Archived`
candidate folder and another folder whose archive its branch must hold:
every other `Archived` folder and every `Landed` overlap folder, candidates
in line order. `states` holds one state per line, in line order.

`decide_stack_cut(id: &str, lines: &[StackedOnLine], states: &[DependencyState], default_branch: &str, held: &[(String, String)]) -> StackCut`
SHALL apply watcher-and-harness "Stacked cut" and "Stacked halt" to the
lines, where `held` lists the pairs of `stack_archive_checks` whose
candidate branch `osq/<candidate>` holds `openspec/changes/archive/<other>`:

1. A line that is not an overlap line halts with `dependency_changed` when its state is `Unapproved`, with the detail `<folder> was rejected or is no longer approved; approve <id> again`, and when it is `Approved` or `Archived` with a hash other than the line's, with the detail `<folder> was approved again after <id>; approve <id> again`. The first such line, in line order, decides.
2. An overlap line whose state is `Unapproved` is left out of the rest.
3. Any kept line that is `Approved` gives `Wait`.
4. When every kept line is `Landed`, or none is kept, it gives `Cut` with `default_branch`.
5. Otherwise it gives `Cut` with `osq/<candidate>` for the first `Archived` candidate, in line order, whose every pair is in `held`; else `Wait` when a kept line is an overlap line; else a `dependency_diverged` halt with the detail `<folders> archived on separate branches; land one and approve <id> again`, the `Archived` folders joined with ` and `.

#### Scenario: Stacked-on lines
- **WHEN** `parse_stacked_on` reads `001-a sha256:1\n  002-b   sha256:2  overlap  orders,,billing \n003-c\n004-d sha256:4 overlap\n005-e sha256:5 other x\n`, written with `\n` escapes
- **THEN** it returns `001-a` `sha256:1` with no overlap, `002-b` `sha256:2` with the overlap `orders` and `billing`, `004-d` `sha256:4` with no overlap, and `005-e` `sha256:5` with no overlap

#### Scenario: Stack cut decisions
- **WHEN** `decide_stack_cut` decides for the id `003`, the default branch `main` and the row's lines, states and held pairs, where `a` is `001-a` and `b` is `002-b`, a declared line records `sha256:1` for `a` and `sha256:2` for `b`, and an overlap line records the same hash for the capability `orders`
- **THEN** it gives the row's decision:

| Lines and states | Held | Decision |
|---|---|---|
| none | none | `Cut` at `main` |
| `a` `Landed` | none | `Cut` at `main` |
| `a` `Approved(sha256:1)` | none | `Wait` |
| `a` `Unapproved` | none | `dependency_changed` with `001-a was rejected or is no longer approved; approve 003 again` |
| `a` `Approved(sha256:9)` | none | `dependency_changed` with `001-a was approved again after 003; approve 003 again` |
| `a` `Archived(sha256:9)` | none | `dependency_changed` with `001-a was approved again after 003; approve 003 again` |
| `a` `Archived(sha256:1)` | none | `Cut` at `osq/001-a` |
| `a` `Archived(sha256:1)`, `b` `Archived(sha256:2)` | none | `dependency_diverged` with `001-a and 002-b archived on separate branches; land one and approve 003 again` |
| `a` `Archived(sha256:1)`, `b` `Archived(sha256:2)` | `(002-b, 001-a)` | `Cut` at `osq/002-b` |
| `a` `Archived(sha256:1)`, `b` `Landed` | none | `Cut` at `osq/001-a` |
| `a` `Unapproved`, `b` `Approved(sha256:2)` | none | `dependency_changed` with `001-a was rejected or is no longer approved; approve 003 again` |
| overlap `a` `Unapproved` | none | `Cut` at `main` |
| overlap `a` `Approved(sha256:9)` | none | `Wait` |
| overlap `a` `Archived(sha256:9)`, overlap `b` `Archived(sha256:2)` | none | `Wait` |
| overlap `a` `Landed`, overlap `b` `Archived(sha256:2)` | none | `Wait` |
| overlap `a` `Landed`, overlap `b` `Archived(sha256:2)` | `(002-b, 001-a)` | `Cut` at `osq/002-b` |
| overlap `a` `Landed`, overlap `b` `Landed` | none | `Cut` at `main` |

#### Scenario: Archive checks
- **WHEN** `stack_archive_checks` reads the row's lines and states, written as in "Stack cut decisions", with `c` the overlap line `003-c sha256:3 overlap orders`
- **THEN** it gives the row's pairs, in order:

| Lines and states | Pairs |
|---|---|
| `a` `Archived(sha256:1)` | none |
| `a` `Archived(sha256:1)`, `b` `Archived(sha256:2)` | `(001-a, 002-b)`, `(002-b, 001-a)` |
| `a` `Archived(sha256:1)`, `b` `Landed`, `c` `Landed` | `(001-a, 003-c)` |
| `a` `Landed`, overlap `b` `Unapproved` | none |
