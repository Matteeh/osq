## MODIFIED Requirements

### Requirement: Validation findings
Every finding the specs kernel's validation returns SHALL be a
`SpecFinding` with a `code`, the `file` it concerns, the 1-based `line` it
points at, the `requirement` name where one applies or none, a one-sentence
`message` that names the requirement or scenario where there is one, and a
`fix` for the human. Every finding blocks, so a finding has no severity. A
`FindingCode` serializes as its code, and its fix is the code's fixed text
below. Lines count from 1 in the text after the line ending rule of
"JavaScript text rules". A finding about a requirement or scenario points
at its header line, one about a REMOVED name or a rename at that entry's
line, one about a `##` heading at the heading, a duplicate or conflict at
the later of the two entries, and a finding about the whole file at line 1.
Each validation function returns its findings sorted by line, and findings
on one line in the order of the table below.

#### Scenario: Finding codes
- **WHEN** each finding code below is serialized and asked for its fix
- **THEN** the code and the fix are as given:

| Code | Fix |
|---|---|
| `missing-purpose` | Add a `## Purpose` section that says what the capability is for. |
| `missing-requirements` | Add a `## Requirements` section with at least one requirement. |
| `requirement-outside-section` | Move the requirement under `## Requirements`, or in a delta spec under an ADDED or MODIFIED section. |
| `delta-section-in-living-spec` | Move the requirements into `## Requirements` and remove the delta heading. |
| `duplicate-requirement` | Rename or remove one of the requirements, so each name is used once. |
| `requirement-without-shall` | State the requirement with SHALL or MUST outside code fences. |
| `requirement-without-scenario` | Add a `#### Scenario:` block with WHEN and THEN bullets. |
| `scenario-without-when` | Add a `- **WHEN**` bullet to the scenario. |
| `scenario-without-then` | Add a `- **THEN**` bullet to the scenario. |
| `duplicate-scenario` | Rename one of the scenarios, so each name is used once in the requirement. |
| `unknown-delta-section` | Use only `## Purpose` and the ADDED, MODIFIED, REMOVED and RENAMED Requirements sections. |
| `empty-delta-section` | Add requirements under the heading, or remove it. |
| `missing-delta-sections` | Add an ADDED, MODIFIED, REMOVED or RENAMED Requirements section. |
| `unpaired-rename` | Pair each `FROM:` line with a `TO:` line directly after it. |
| `invalid-rename` | Write each side as `- FROM:` or `- TO:` and a backticked requirement header. |
| `conflicting-delta` | Name the requirement in one operation only; after a rename, MODIFIED uses the new name. |
| `unknown-requirement` | Name a requirement the living spec has, or add a new one under ADDED. |
| `change-without-delta` | Add a delta spec at `specs/<capability>/spec.md`. |
| `text-outside-requirement` | Move the text into a requirement or the proposal, or delete it. |

### Requirement: Delta spec validation
`validate_delta(file, text)` SHALL return the findings of one delta spec
that need no living spec, each with `file` as given, where `text` reads as
"Delta specs" says and headings and requirement headers count only outside
code fences:

- `unknown-delta-section` for each `##` heading whose trimmed title,
  lowercased, is neither one of the four delta section titles nor
  `purpose`;
- `empty-delta-section` for each delta section heading whose section holds
  no requirement header and no line "Delta specs" reads as a removed name
  or a FROM, TO or invalid rename line;
- `missing-delta-sections` when the text has no delta section heading;
- `requirement-outside-section` for each requirement header outside an
  ADDED, MODIFIED or REMOVED section, text before the first `##` heading
  included, with that requirement's name;
- `unpaired-rename` for each unpaired rename side, at its line, with its
  name;
- `invalid-rename` for each invalid rename line, at its line;
- `duplicate-requirement` for each name an earlier entry of the same kind
  has, the kinds being ADDED, MODIFIED, REMOVED, RENAMED FROM and RENAMED
  TO, sections of one title counted together;
- `conflicting-delta` for each pair of entries with the same name in ADDED
  and MODIFIED, ADDED and REMOVED, MODIFIED and REMOVED, a RENAMED FROM and
  MODIFIED, a RENAMED FROM and REMOVED, or a RENAMED TO and ADDED, at the
  later entry, with that name;
- the findings of "Requirement validation" for each ADDED and MODIFIED
  requirement;
- `text-outside-requirement` for text that archiving leaves out, at its first
  line and once per place: a line that is not blank above the first `##`
  heading, a title line starting `# ` aside, or between an ADDED or MODIFIED
  heading and its first requirement header. A comment, a code fence and any
  other heading count as text. The place ends at the first requirement
  header, and text in any other section is no finding.

#### Scenario: Delta spec findings
- **WHEN** each delta spec fixture below, under `crates/kernel/specs/tests/fixtures/validate/delta/`, is validated
- **THEN** its findings are as given:

| File | Findings |
|---|---|
| `valid.md` | none |
| `unknown-delta-section.md` | `unknown-delta-section` at line 12 |
| `empty-delta-section.md` | `empty-delta-section` at line 12 |
| `missing-delta-sections.md` | `missing-delta-sections` at line 1 |
| `unpaired-rename.md` | `unpaired-rename` at line 7 for `Orphan` |
| `invalid-rename.md` | `invalid-rename` at line 7 |
| `conflicting-delta.md` | `conflicting-delta` at line 14 for `Both` |
| `duplicate-requirement.md` | `duplicate-requirement` at line 14 for `Twice` |
| `requirement-outside-section.md` | `requirement-outside-section` at line 6 for `Stray` |
| `requirement-without-scenario.md` | `requirement-without-scenario` at line 5 for `Bare` |
| `text-outside-requirement.md` | `text-outside-requirement` at line 3 and at line 7 |

#### Scenario: Text that archiving drops
- **WHEN** each delta text below is validated, `<A>` being the block `### Requirement: A\nThe system SHALL a.\n\n#### Scenario: S\n- **WHEN** a\n- **THEN** b\n`
- **THEN** its only findings are `text-outside-requirement` at the lines given:

| Text | Lines |
|---|---|
| `# Title\n\n## ADDED Requirements\n\n<A>` | none |
| `# Title\nLost.\nMore.\n\n## ADDED Requirements\n<A>` | 2 |
| `## added requirements\nLost.\n<A>` | 2 |
| `## MODIFIED Requirements\n<!-- Lost. -->\n<A>` | 2 |
| `## ADDED Requirements\n### Notes\n<A>` | 2 |
| ``## ADDED Requirements\n```\n# Lost\n```\n<A>`` | 2 |
| ``` ```\n# Lost\n```\n## ADDED Requirements\n<A> ``` | 1 |
| ``## Purpose\nKept.\n\n## REMOVED Requirements\nWhy.\n- `### Requirement: B`\n\n## ADDED Requirements\n<A>`` | none |
| ``## ADDED Requirements\n<A>\nStill the block.\n\n## RENAMED Requirements\nWhy.\n- FROM: `### Requirement: B`\n- TO: `### Requirement: C`\n`` | none |

### Requirement: Delta merge
`merge_delta(base, capability, delta)` SHALL return the living spec text
that TypeScript's `mergeDelta` returns for the same base text, capability
and parsed delta, byte for byte apart from the blank line after a new
spec's `## Purpose`, or the `MergeError` of "Merge refusals".
With no base, or a base that is only whitespace, it merges into
`# <capability> Specification`, a `## Purpose` line, a blank line as
`openspec archive` writes since 2.1.1, the delta's purpose or `TBD - created by archiving change <capability>.
Update Purpose after archive.`, and an empty `## Requirements` section.
It splits the base at its first `## Requirements` heading outside code
fences into the text before it, the heading line, the text before the
first requirement header, the requirement blocks, and the text from the
next `##` heading on. It then applies the renames, the removals (only
when there is a base), the modifications and the additions, in that
order. A rename rewrites the block's first line to
`### Requirement: <to>`, a modification replaces the whole block, and an
ADDED block equal to an existing block after both are trimmed changes
nothing. The text is written back as the text before, the heading line,
the text before the first header when it is not blank, each surviving
block in its old place and each new block after them, joined by one
blank line, then the text after. Runs of blank lines outside fences
become one, and the text ends with one newline. A base with no
Requirements heading keeps all of its text as given, a leading BOM
included, followed by a new `## Requirements` heading.

`merge_living_spec(base, capability, delta)` SHALL return the same text,
or none when that text holds no requirement, as `mergeLivingSpec` does.
Neither function touches the disk.

#### Scenario: Merge cases
- **WHEN** each case folder below, under `crates/kernel/specs/tests/fixtures/merge/cases/`, is merged with the capability `cap`, its `base.md` as the base or none when the file is absent, and its `delta.md` parsed by `parse_delta`
- **THEN** `merge_delta` gives the text of the case's `merged.md`, and `merge_living_spec` gives the result as given:

| Case | `merge_living_spec` |
|---|---|
| `ops` | the text of `merged.md` |
| `new-purpose` | the text of `merged.md` |
| `new-no-purpose` | the text of `merged.md` |
| `new-removed-ignored` | the text of `merged.md` |
| `same-added` | the text of `merged.md` |
| `no-requirements-header` | the text of `merged.md` |
| `fence` | the text of `merged.md` |
| `emptied` | none |

### Requirement: Change merge
`merge_change(change_dir, specs_dir)` SHALL merge each delta spec of a
change as TypeScript's `applyOpenSpecDeltas` does, and write nothing. It
reads the `spec.md` of each folder directly under `change_dir/specs`,
folders in byte order of their names, skipping a folder without a
`spec.md` file, and merges it with `merge_living_spec` into the living
spec at `specs_dir/<folder>/spec.md`, or none when that is not a file. It
returns one `MergedSpec { capability, delta, text }` per delta spec, in
that order: the folder name, the delta's joined path, and the merged text
or none for a capability the change empties. A change with no `specs`
folder gives none. A delta or living spec that cannot be read or is not
UTF-8 is `MergeChangeError::Read` holding the `SpecsError` read error
naming its path, and the first delta that cannot be applied is
`MergeChangeError::Merge { path, error }`, with the delta's path and the
`MergeError`.

#### Scenario: Change merges
- **WHEN** each change below, under `crates/kernel/specs/tests/fixtures/merge/validate/changes/`, is merged against `crates/kernel/specs/tests/fixtures/merge/validate/specs/`
- **THEN** the result is as given, and each text equals `merge_living_spec` of the same living spec and delta:

| Change | Result |
|---|---|
| `clean` | `alpha` with a text |
| `emptied` | `beta` with none |
| `fresh` | `gamma` with a text starting `# gamma Specification\n\n## Purpose\n\nGamma for the merged validation fixture.\n` |
| `refused` | a merge error naming `specs/alpha/spec.md` under the change, with `ModifiedMissing` for `alpha` and `Missing` |

#### Scenario: Change merge edges
- **WHEN** each change below, written under a temporary folder, is merged against `crates/kernel/specs/tests/fixtures/merge/validate/specs/`
- **THEN** the result is as given:

| Change | Result |
|---|---|
| a change with no `specs` folder | no merged spec |
| a change whose only delta folder `alpha` holds no `spec.md` | no merged spec |
| a change whose `specs/alpha/spec.md` holds the bytes `0xff 0xfe` | a read error naming that `spec.md` |

### Requirement: Archive parity cases
The specs kernel's merge SHALL give, for each case of
`tests/fixtures/openspec-diff/`, the result TypeScript osq's archive
gives, apart from the blank line after a new spec's `## Purpose`, compared
with frozen copies under
`crates/kernel/specs/tests/fixtures/merge/openspec-diff/`. Each copy holds
the case's `case.json`, its `specs/` when it has one, the delta specs of
its changes under `changes/<change>/specs/`, and either `expected/`, the
living specs TypeScript's `applyOpenSpecDeltas` wrote, with that blank line
added in `new-capability` and `second-change`, or `error.txt`,
the message of the `DeltaMergeError` it threw. The tests never run
`node`, `openspec` or `osq`.

#### Scenario: Differential cases
- **WHEN** each case below has its changes merged with `merge_change` in byte order of their folder names, starting from a copy of its `specs/` or from no living spec, and each merged text is written to that copy, or its folder removed when the text is none, before the next change
- **THEN** the result is as given:

| Case | Result |
|---|---|
| `added` | the copy equals `expected/`, file for file |
| `given-and` | the copy equals `expected/`, file for file |
| `modified` | the copy equals `expected/`, file for file |
| `new-capability` | the copy equals `expected/`, file for file |
| `removed` | the copy equals `expected/`, file for file |
| `renamed` | the copy equals `expected/`, file for file |
| `second-change` | the copy equals `expected/`, file for file |
| `bare-rename` | a merge error whose `Display` equals `error.txt` |
| `dropped-scenario` | a merge error whose `Display` equals `error.txt` |
| `duplicate-added` | a merge error whose `Display` equals `error.txt` |

### Requirement: Archive replay
Replaying this repository's archive with `merge_change` SHALL give its
living specs. The replay starts from no living spec and merges, in this
order: the archived change folders under `openspec/changes/archive/`
whose `.run/events/change.jsonl` holds no `archived` event with a string
`timestamp`, in byte order of their names; then the other archived
folders, by the `timestamp` of the last such event, then by name; then
each folder directly under `openspec/changes/` other than `archive` that
holds `.run/archive-specs.json`, in byte order of names, because archive
has applied its deltas for its change-level verify. Lines of the events
file that are not JSON objects are ignored. Every capability that has a
folder under `openspec/specs/` or a delta in a replayed change is
checked: one whose replay ends with none has no living `spec.md`, and
every other one's living `spec.md` equals its replay byte for byte, once
the first `## Purpose\n\n` of each is read as `## Purpose\n`. A living spec
keeps the bytes it was created with, and only a merge that follows OpenSpec
2.1.1 or newer writes that blank line.

#### Scenario: Living specs replay
- **WHEN** the archive and the changes being archived in this repository are replayed
- **THEN** every checked capability matches its living spec apart from the blank line after `## Purpose`

### Requirement: OpenSpec validate parity
The specs kernel's validation SHALL give the same pass or fail as
`openspec validate --strict --json --no-interactive` on every item below,
except the fixed differences of "Validate differences". The OpenSpec CLI is
the one `OSQ_OPENSPEC_BIN` names, or
`packages/openspec-parity/node_modules/.bin/openspec` under the repository
root when that variable is unset or empty, run with
`OPENSPEC_TELEMETRY=0` in a temporary project. An item passes in OpenSpec
when its report is valid, or when every error and warning in it says
`Requirement text is very long (>500 characters)`, the one rule osq does not
follow (ADR 026). A missing CLI fails the test, naming the path.

- Each living spec under `openspec/specs/`: OpenSpec validates a copy of
  the folder with `--specs`, one item per capability, and the Rust side
  passes when `validate_living_spec` gives no finding.
- Each archived change under `openspec/changes/archive/`, in the landing
  order of "Archive replay", against the living specs that replaying the
  changes before it gives: OpenSpec validates the change with
  `<name> --type change`, in a project holding that replay as
  `openspec/specs/` and the change's `proposal.md`, `tasks.md` and
  `specs/` under `openspec/changes/<name>/`. The Rust side passes when
  `validate_change` gives no finding and `validate_merged_change` gives no
  finding and no error, against the same replay. The replay then merges
  the change with `merge_change`.
- Each living spec fixture under
  `crates/kernel/specs/tests/fixtures/validate/living/`, as the only spec
  of a project, named after its file stem and validated with
  `<stem> --type spec`. The Rust side runs `validate_living_spec`.
- Each delta spec fixture under
  `crates/kernel/specs/tests/fixtures/validate/delta/`, as
  `specs/alpha/spec.md` of a change `parity` with no living spec. The Rust
  side runs `validate_delta`.
- Each change under
  `crates/kernel/specs/tests/fixtures/validate/targets/changes/`, with
  `targets/specs/` as the living specs. The Rust side runs
  `validate_change` and `validate_merged_change` as for an archived change.

A change written to a temporary project without a `proposal.md` gets one
holding `# Parity fixture\n`, because OpenSpec reads a change only through
its proposal. The test prints every item whose results differ, not only
the first. The validate and merge fixture tests are its fast
counterparts.

#### Scenario: Validate differences
- **WHEN** the items of "OpenSpec validate parity" are validated by both
- **THEN** every item gives the same result in both, except exactly these, each of which differs as given:

| Item | Rust | OpenSpec | Why |
|---|---|---|---|
| `fixtures/validate/living/valid.md` | pass | fail | OpenSpec warns that a Purpose under 50 characters is too brief, which ADR 026 does not port |
| `fixtures/validate/delta/empty-delta-section.md` | fail | pass | ADR 026 makes every delta section well formed |
| `fixtures/validate/delta/invalid-rename.md` | fail | pass | ADR 026 makes every delta section well formed |
| `fixtures/validate/targets/changes/unknown` | fail | pass | OpenSpec checks targets only at archive, and ADR 026 checks them at validate |
