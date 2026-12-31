# rust-docs Specification

## Purpose

The docs feature gives the dashboard's docs page: one page per living capability and one per decision, with the code, the tests and the last changes behind each capability.

## Requirements

### Requirement: Code ownership
<!-- source: crates/features/docs/** -->
The rust-docs capability SHALL own the `osq-feature-docs` crate: its manifest,
its source, its tests and their fixtures.

#### Scenario: Docs crate ownership
- **WHEN** file ownership is resolved for the docs feature
- **THEN** system maps `crates/features/docs/**` to rust-docs

### Requirement: Docs operation
`osq-feature-docs` SHALL expose one public item, the unit struct
`DocsFeature`, which implements rust-core's `Feature`. Its name SHALL be
`docs`, it SHALL have no commands, and its operations SHALL be `docs`, with the
summary `Every capability and decision: rules, code, tests and recent changes`
and the path `docs`, and then `links` of "Links operation", with the summary
`Which parts of the software use which other parts` and the path `links`. Both
have the access `Read` and no inputs. `call` SHALL answer `docs` with the
"Docs document" of the call's root as JSON, and an operation that is neither with
`FeatureError::unknown_operation`. `run` SHALL return
`FeatureError::unknown_command`.

#### Scenario: Docs operation offered
- **WHEN** a test reads `DocsFeature`'s name, commands and operations, calls the operation `system` and runs the command `docs`
- **THEN** they are as above, and the errors are `unknown_operation("system")` and `unknown_command("docs")`

### Requirement: Docs document
The docs document SHALL be the object TypeScript's `buildDocsSite` gives for
`/api/docs`, with the same members and values but for `codeMap`: `version`, the
number 1; `groups`, each with a `name` and its `capabilities` by name, the
groups by name and last a group `ungrouped` of the capabilities whose sidecar
names no group or does not read, when there are any; `capabilities`, one page
for each living capability by name; and `adrs`, one page for each decision by
number.

#### Scenario: Fixture docs
- **WHEN** the crate's fixture project `tests/fixtures/docs-project` is read
- **THEN** the document equals `tests/fixtures/golden/docs-project.json`, which `print-docs-golden.mjs.txt` beside it printed with TypeScript's `buildDocsSite`

#### Scenario: An empty project has empty docs
- **WHEN** a folder without `openspec/` and `decisions/` is read
- **THEN** the version is 1, and `groups`, `capabilities` and `adrs` are empty lists

### Requirement: Capability pages
A capability's page SHALL have its `name`; its `group`, or null; the `purpose`
of its living spec; `requirements`, each with its `name`, the names of its
`scenarios`, and `shall`: the first sentence of its body that has `SHALL`, or
the first sentence when none has, without HTML comments; `decisions`, the
accepted decisions that govern it by number, each with `number`, `title`,
`rule` and `appliesToAll`; `ownership`, the patterns its code ownership names;
`codeMap`; and `recentChanges`. A sentence ends at a word that ends with `.`,
`!` or `?`. A living spec that does not read SHALL have no page.

#### Scenario: A capability page
- **WHEN** the page of `refunds` in the fixture project is read, whose sidecar names the group `billing` and whose second requirement has no `SHALL`
- **THEN** its group is `billing`; its requirements are `Refund time`, with the scenario `On time` and the sentence `A refund SHALL arrive within 3.5 days.`, and `Refund note`, with no scenario and `Every refund has a note on two lines`; and its decisions are 002, which applies to all, and 005, which applies to the group

### Requirement: Recent changes
`recentChanges` SHALL list the last 5 archived changes, the highest number
first, that have a delta for the capability: each with `id`, the folder's
leading digits; `folder`; `archivedOn`, the day of its archive time as
`YYYY-MM-DD`, or null when none is recorded; and `goal`, the first sentence of
its proposal's `## Goal`, or empty text.

#### Scenario: The last changes of a capability
- **WHEN** the fixture project is read, where the changes 001 to 007 have a delta for `pricing`, and `0010-late` and `009-refunds` have one for `refunds` and no archive time, the second no goal
- **THEN** `pricing` lists 007, 006, 005, 004 and 003, and `refunds` lists `0010-late` with the goal `Wait for v1.5 of it?` and then `009-refunds` with empty text, both with `archivedOn` null

### Requirement: Decision pages
A decision's page SHALL have `number`, `title`, `status`, `date`, `path`,
`rule`, `appliesTo` (`all`, the names as written, or null) and `supersededBy`;
`capabilities`, the living capabilities it governs; and `body`, the file's text
below its frontmatter without the first line that starts with `# `, trimmed.

#### Scenario: A decision page
- **WHEN** the fixture project's decisions are read, where 005 applies to `group:billing`, has no date, and has text before its title and a second line that starts with `# `, and 004 supersedes 003
- **THEN** 005 has `appliesTo` `["group:billing"]`, the capabilities `pricing` and `refunds`, a null date, and a body that lacks only the title line; and 003 has `supersededBy` `004`

### Requirement: Code map
A page's `codeMap` SHALL come from the tags of rust-linter's link graph: one
entry for each scenario of the capability in spec order, with the names of its
`requirement` and `scenario`; `functions`, the items whose `Implements:` line
names the requirement, by file and line, each once with `file`, `line` and
`name`; and `tests`, the files with a test whose `Covers:` line names the
scenario, by name, each once. It SHALL be null when no tag names a requirement
or a scenario of the capability, and for a project without a Rust workspace. A
module's tag has no line and SHALL give no entry. TypeScript's `@scenario` tags
SHALL not be read.

#### Scenario: Code behind each scenario
- **WHEN** a workspace's `a/src/lib.rs` has a module, a struct on line 5 and a function `round` on line 9 that implement `tax/round-once`, `a/src/first.rs` a function `half` on line 2 that does, and `a/tests/tax.rs` two tests that cover `tax/half-up`; the capability `tax` has the requirement `Round once` with the scenarios `Half up` and `No test`, and `Loose` with `No code`; the capability `untagged` has a requirement and a scenario of the same names; only a test names the scenario `Zero rate` of `vat`, and only a function the requirement `Border` of `zone`
- **THEN** the code map of `tax` is as below, that of `untagged` is null, and those of `vat` and `zone` hold the test without a function and the function without a test:

| Requirement | Scenario | Functions | Tests |
|---|---|---|---|
| `Round once` | `Half up` | `half`, `Tax`, `round` | `a/tests/tax.rs` |
| `Round once` | `No test` | `half`, `Tax`, `round` | none |
| `Loose` | `No code` | none | none |

### Requirement: Links operation
The operation `links` SHALL answer with `{"parts": [...]}`: every capability that
owns the `Cargo.toml` of a member of the root's Cargo workspace, by name. Each
part has its `name` and `uses`, the names of the other capabilities whose
members its own members use, as rust-linter "Member uses" gives them, each once
and by name. A member that no capability owns gives no part and is in no `uses`.
A root without a `Cargo.toml` SHALL give no parts, because osq reads uses from
Rust workspaces only. A workspace that cannot be read SHALL give
`FeatureError::failed` for `links`.

#### Scenario: Parts that use each other
- **GIVEN** the crate `shop` of `selling`, the crates `price/a` and `price/b` of `pricing`, the crate `mail` of `letters`, the crate `lost` of nobody, and `website`, which owns no crate
- **WHEN** `shop` uses `lost`, both price crates and a crate from outside, `price/a` uses `price/b`, and `price/b` and `lost` use `mail`
- **THEN** the parts are `letters`, which uses nothing, `pricing`, which uses `letters`, and `selling`, which uses `pricing`

#### Scenario: Links of other projects
- **WHEN** `links` is called on a project without a `Cargo.toml`, and again when it has one without a workspace
- **THEN** the first gives no parts, and the second fails with a text that starts with `links failed: `
