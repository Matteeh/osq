# Spec Delta: rust-capability

## Purpose
The capability feature writes a capability rename or split into an unapproved change as the deltas TypeScript's `osq capability` writes, so moving requirements between capabilities needs no TypeScript.

## ADDED Requirements

### Requirement: Code ownership
<!-- source: crates/features/capability/** -->
The rust-capability capability SHALL own the `osq-feature-capability`
crate: its manifest, its source, its tests and their fixtures.

#### Scenario: Capability crate ownership
- **WHEN** file ownership is resolved for the capability feature
- **THEN** system maps `crates/features/capability/**` to rust-capability

### Requirement: Move map
`read_move_map(text: &str) -> Result<Vec<MoveTarget>, String>` in
`osq-feature-capability` SHALL read a split's YAML map as TypeScript's
`readMoveMap` does, returning the targets in map order or the message
TypeScript throws. `MoveTarget` SHALL be public, derive `Debug`, `Clone`,
`PartialEq` and `Eq`, and hold `name: String`, `group: Option<String>`,
`purpose: Option<String>`, `source: Option<Vec<String>>` and
`requirements: Vec<String>`, every text trimmed. `group` and `purpose` are
`None` unless a non-blank string, and `source` is `None` unless a list with
at least one non-blank string, keeping only those.

#### Scenario: Map targets
- **WHEN** `read_move_map` reads `counting:\n  purpose: " Counts "\n  source: [src/counting/**, " ", 7]\n  group: tally\n  requirements: [Count]\npricing:\n  requirements: [" Price "]\n`, written with `\n` escapes
- **THEN** it returns `counting` with group `tally`, purpose `Counts`, source `src/counting/**` and requirements `Count`, then `pricing` with no group, purpose or source and requirements `Price`

#### Scenario: Map text refusals
- **WHEN** `read_move_map` reads the row's map
- **THEN** it returns the row's message:

| Map | Message |
|---|---|
| `{}` | `the map must name at least one capability` |
| `[a]` | `the map must name at least one capability` |
| `a: [` | `the map must name at least one capability` |
| `counting: { purpose: P, source: [s], requirements: [] }` | `map entry counting lists no requirement` |
| `counting: { purpose: P, source: [s] }` | `map entry counting lists no requirement` |
| `counting: { requirements: [" "] }` | `map entry counting lists no requirement` |
| `counting: { purpose: P, source: [s], requirements: [Count, Count] }` | `requirement "Count" is mapped twice` |
| `a: { requirements: [Count] }\nb: { requirements: [Count] }` | `requirement "Count" is mapped twice` |
| `counting: { purpose: P, source: [s], requirements: [Code ownership] }` | `Code ownership is generated; leave it out of the map` |

### Requirement: Generated proposal edit
`edit_generated_proposal(content: &str, edit: &ProposalEdit) -> Result<String, String>`
SHALL edit a change's `proposal.md` as spec-lint-and-approve "Generated
move proposal" says, with one difference: it SHALL change only the
frontmatter keys `generated` and `creates` and keep every other
frontmatter line byte for byte, where TypeScript reprints the whole
frontmatter with the `yaml` package. `ProposalEdit` SHALL be public and
hold `kind` (`rename` or `split`), `from`, `to` (the targets in order),
`creates` (one name and group per new target), `written` and `naming`.

- `generated` is written as `generated:`, `  kind: <kind>`, `  from: <from>`, `  to:` and one `    - <target>` line per target. It replaces an existing top-level `generated` key and the lines indented under it in place, and is otherwise added after the last frontmatter line.
- `creates` is written as `creates:` and one entry per item: an existing scalar entry as `  - <name>`, an existing or new mapping entry as `  - name: <name>` and `    group: <group>`. The existing entries keep their order, an entry whose name a new target has is replaced in place by the new one, and the other new ones follow in order. It replaces an existing top-level `creates` key and the lines indented under it in place, flow or block, and is otherwise added after `generated`.
- The body loses any `## Generated` section up to the next `## ` heading, its trailing whitespace is trimmed, and the new section ends it, as TypeScript's `withGeneratedSection` does.
- A proposal with no frontmatter returns `proposal.md has no frontmatter`.

`read_generated_names(content: &str) -> Vec<String>` SHALL give the
names an existing `generated` key holds, `from` first and then each `to`,
as TypeScript's `readGeneratedNames` does.

For a proposal whose frontmatter holds only short plain scalars and block
lists, the output SHALL be byte for byte what TypeScript's
`editGeneratedProposal` gives.

#### Scenario: Proposal edits match TypeScript
- **WHEN** `edit_generated_proposal` edits each input of `tests/fixtures/proposal-edit/`, printed with TypeScript's `editGeneratedProposal` by the script beside them, with the row's edit
- **THEN** it returns the bytes of the row's TypeScript output:

| Input | Edit |
|---|---|
| `title: T`, `depends_on: ["001"]`, a `## Goal` body | rename `gadgets` to `widgets`, creates `widgets` in `inventory`, written `specs/gadgets/spec.md`, `specs/widgets/osq.yml` and `specs/widgets/spec.md`, naming `osq.config.ts` and `tests/gadgets.test.ts` |
| `title: T`, `creates:` with `  - old-name`, `  - name: b` and `    group: g`, a body with `## Generated`, `old` and `## After` sections | split `a` to `b` and `c`, creates `b` in `g2` and `c` in `ungrouped`, written `specs/a/spec.md`, naming none |
| `title: T` and `generated:` with kind `rename`, from `a` and to `b`, an empty body | rename `a` to `c`, creates `c` in `ungrouped`, written `specs/a/spec.md`, naming none |

#### Scenario: Other frontmatter lines are kept
- **WHEN** `edit_generated_proposal` edits a proposal whose frontmatter is `title: <a plain title of 120 characters>`, `features:`, `  reads: [a, b]` and `# note`, with the first row's edit of "Proposal edits match TypeScript"
- **THEN** the output's frontmatter starts with those four lines unchanged, then the `generated` and `creates` lines

#### Scenario: Generated names
- **WHEN** `read_generated_names` reads the row's proposal
- **THEN** it returns the row's names:

| Proposal | Names |
|---|---|
| `---\ngenerated:\n  kind: split\n  from: a\n  to:\n    - b\n    - c\n---\n` | `a`, `b`, `c` |
| `---\ngenerated: rename\n---\n` | none |
| `---\ntitle: T\n---\n` | none |
| `no frontmatter` | none |

### Requirement: Naming files
`find_naming_files(project_root: &Path, capability: &str) -> Vec<String>`
SHALL give every file under the project root that names the capability, as
TypeScript's `findNamingFiles` does: the paths relative to the root with
`/` separators, sorted by their bytes, of every file whose bytes hold no NUL
and, read as UTF-8 with invalid sequences replaced, hold the capability
with no ASCII letter, digit, `_` or `-` directly before or after it. It
SHALL not descend into `openspec/`, into a directory named `node_modules`,
`dist` or `target`, or into one whose name starts with `.`, and SHALL
never change a file it reads.

#### Scenario: Files that name the capability
- **WHEN** `find_naming_files` scans a scratch project for `gadgets` that holds the row's file with the row's text
- **THEN** the row's file is listed or not as the row says:

| File | Text | Listed |
|---|---|---|
| `tests/gadgets.test.ts` | `import "gadgets";` | yes |
| `osq.config.ts` | `['gadgets']` | yes |
| `NOTES.md` | `see gadgets-extra` | no |
| `a.txt` | `my_gadgets` | no |
| `b.txt` | `gadgets` | yes |
| `c.bin` | `gadgets` and a NUL byte | no |
| `dist/x.js` | `gadgets` | no |
| `node_modules/m/x.js` | `gadgets` | no |
| `target/debug/x` | `gadgets` | no |
| `.cache/x` | `gadgets` | no |
| `openspec/specs/gadgets/spec.md` | `gadgets` | no |

#### Scenario: Naming files are sorted
- **WHEN** `find_naming_files` scans a scratch project whose `b.txt`, `a/z.txt` and `A.txt` each hold `gadgets`
- **THEN** it returns `A.txt`, `a/z.txt` and `b.txt`, in that order

### Requirement: Capability feature
`osq-feature-capability` SHALL expose the struct `CapabilityFeature`,
which implements rust-core's `Feature` as ADR 028 says and derives `Clone`,
`Copy`, `Debug`, `Default`, `PartialEq` and `Eq`, with `new()`. Its `name`
SHALL be `capability`, and its one command SHALL be `capability`, in the
Plumbing group, with the summary
`generate the deltas that rename or split a capability into a change`,
the usage
`rename <old> <new> --change <id> | split <old> --map <file> --change <id>`,
the arguments `<old>` and `<new>`, and the options `--change <id>` and
`--map <file>`. It SHALL accept `rename`, two names and `--change <id>`,
or `split`, one name, `--map <file>` and `--change <id>`, with each option
given once, anywhere after the subcommand. Any other arguments SHALL give
`FeatureError::usage("capability", "expected rename <old> <new> --change <id> | split <old> --map <file> --change <id>")`,
and a command other than `capability` `FeatureError::unknown_command`.

#### Scenario: Capability feature commands
- **WHEN** a test reads the name and commands of `CapabilityFeature::new()`
- **THEN** the name is `capability`, and the one command has the name, group, summary, usage, arguments and options the requirement gives

#### Scenario: Capability argument errors
- **WHEN** `CapabilityFeature::new()` runs `capability` with the row's arguments on a root that holds no `openspec/` folder
- **THEN** it gives the `Usage` error of the requirement and the root stays empty:

| Arguments |
|---|
| none |
| `rename`, `a` |
| `rename`, `a`, `b` |
| `rename`, `a`, `b`, `--change` |
| `rename`, `a`, `b`, `--change`, `1`, `--change`, `2` |
| `rename`, `a`, `b`, `--map`, `m.yml`, `--change`, `1` |
| `split`, `a`, `--change`, `1` |
| `split`, `a`, `b`, `--map`, `m.yml`, `--change`, `1` |
| `move`, `a`, `b`, `--change`, `1` |

### Requirement: Capability move
`capability` SHALL write a rename or a split into the change as
spec-lint-and-approve "Generated capability move" and "Generated move map"
say, with the refusal messages they give, through
`edit_generated_proposal`, `find_naming_files` and, for a split,
`read_move_map` on the map file read relative to the root. The change is
the active change folder in the root that rust-storage `find_change`
resolves for `<id>`. The living specs are read with the specs kernel:
`<old>`'s requirement blocks are the `raw` blocks of
`parse_living_spec`, in living order, and its purpose is that spec's
purpose. Every refusal, a map or a change it cannot find or read included,
SHALL be `FeatureError::failed` with the command `capability` and the
message, and SHALL write nothing. On success its text SHALL be one line
`wrote <path>` per written path, relative to the change folder, in write
order, then `<n> file(s) outside the specs name <old>; proposal.md lists them`,
each line followed by a newline.

#### Scenario: Moves match TypeScript
- **WHEN** `CapabilityFeature::new()` runs `capability` with the row's arguments on a scratch copy of `tests/fixtures/move/project`, run again for the row that says so
- **THEN** its output text is the row's golden text, and the change folder `openspec/changes/002-move/` of the copy holds exactly the files of the row's golden folder under `tests/fixtures/move/expected/`, byte for byte, which TypeScript's `generateCapabilityMove` wrote for the same project:

| Arguments | Golden |
|---|---|
| `rename`, `gadgets`, `widgets`, `--change`, `2` | `rename` |
| `rename`, `gadgets`, `widgets`, `--change`, `2`, then `rename`, `gadgets`, `gizmos`, `--change`, `002-move` | `rename-again` |
| `split`, `gadgets`, `--map`, `split.yml`, `--change`, `2` | `split` |
| `split`, `gadgets`, `--map`, `split-all.yml`, `--change`, `2` | `split-all` |

#### Scenario: Move refusals
- **WHEN** `CapabilityFeature::new()` runs `capability` with the row's arguments on a scratch copy of `tests/fixtures/move/project`, changed as the row says
- **THEN** it fails with the command `capability` and the row's message, and every file of the copy is unchanged:

| Arguments | Change to the copy | Message |
|---|---|---|
| `rename`, `gadgets`, `widgets`, `--change`, `2` | `openspec/changes/002-move/.run/approved` written | `change 002-move is approved; generate the move into an unapproved change` |
| `rename`, `ghosts`, `widgets`, `--change`, `2` | none | `capability ghosts has no living spec` |
| `rename`, `gadgets`, `pricing`, `--change`, `2` | none | `capability pricing already has a living spec` |
| `rename`, `gadgets`, `Widgets`, `--change`, `2` | none | `Widgets is not a capability name; use lowercase words joined by -` |
| `split`, `gadgets`, `--map`, `bad.yml`, `--change`, `2` | `bad.yml` holds `gadgets: { requirements: [Count] }` | `the map cannot name gadgets` |
| `split`, `gadgets`, `--map`, `bad.yml`, `--change`, `2` | `bad.yml` holds `counting: { source: [s], requirements: [Count] }` | `map entry counting needs purpose and source` |
| `split`, `gadgets`, `--map`, `bad.yml`, `--change`, `2` | `bad.yml` holds `pricing: { group: g, requirements: [Count] }` | `map entry pricing already has a living spec; leave out purpose, group and source` |
| `split`, `gadgets`, `--map`, `bad.yml`, `--change`, `2` | `bad.yml` holds `counting: { purpose: P, source: [s], requirements: [Ghost] }` | `gadgets has no requirement "Ghost"` |

#### Scenario: Missing map file
- **WHEN** `CapabilityFeature::new()` runs `capability` with `split`, `gadgets`, `--map`, `missing.yml`, `--change`, `2` on a scratch copy of `tests/fixtures/move/project`
- **THEN** it fails with the command `capability` and a message naming `missing.yml`, and every file of the copy is unchanged
