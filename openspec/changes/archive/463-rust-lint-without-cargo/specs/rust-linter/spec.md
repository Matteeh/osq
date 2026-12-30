# Spec Delta: rust-linter

## MODIFIED Requirements

### Requirement: Link graph build
`build_link_graph(root, decisions, openspec)` SHALL build ADR 024's link
graph for the project at `root` from its files, with `decisions` and
`openspec` the project-relative folders of its ADRs and its specs. It
adds, in this order:

1. One `Adr` node per ADR that `read_decisions` reads, keyed by its number
   as written, named by its title, at its path with no line, with its
   status. For each ADR, in read order: an `applies_to` edge per
   `applies_to` entry, to `group:<name>` for a `group:<name>` entry and
   to `capability:<entry>` otherwise, none for `all`; a `governs` edge
   to each capability its `governs` names, or to every capability node
   when it governs all; and, when it has `superseded_by`, a `supersedes`
   edge to it from the ADR that number names. Each of these edges is at
   the ADR's path with no line.
2. One `Capability` node per folder directly under `<openspec>/specs`
   that holds a `spec.md`, in folder name order by bytes, read with
   `read_living_spec`, named by the folder and at that `spec.md` with no
   line. For each requirement, a `Requirement` node keyed
   `<capability>/<tag_id(name)>` and named by the requirement's name,
   then a `Scenario` node for each of its scenarios, keyed
   `<capability>/<tag_id(name)>` and named by the scenario's name, all at
   that `spec.md` with no line. Then one `Group` node, with no location,
   per distinct group in the decision records' groups, in byte order.
3. One `File` node per Rust file of the Cargo workspace at `root`, and
   none when `root` has no `Cargo.toml`: for
   each member, in the order the root `Cargo.toml` lists them, every
   `.rs` file under its `src/` and `tests/` folders, at any depth, except
   under `tests/fixtures/`, in byte order of their paths. Its key is the
   path relative to `root` written with `/`. For each file, after its
   `File` node, its `code_tags` items in source order: a `Test` node for
   a test and an `Item` node otherwise, keyed `<file>::<item name>`,
   named by the item name, at the file and the item's line, with
   `public` and `function` as `code_tags` gives them. Then the file's
   tags, as edges from its `File` node, and each item's tags, as edges
   from the item's node, at the file and the tag's line: `Implements` is
   an `implements` edge to `requirement:<target>`, `Covers` a `covers`
   edge to `scenario:<target>`, and `Adr` a `governs` edge to the item's
   or file's node from the ADR the target names.
4. For each capability `read_capability_ownership` returns, in its order,
   an `owns` edge to each `File` node, in id order, whose path its globs
   cover under `scope_covers_path`, at the capability's `spec.md` with no
   line.

A tag target is kept as written, so a target that names no node gives a
dangling edge. A number names the first ADR, in read order, whose number
is the same value when both are ASCII digits, such as `3` naming `003`,
and is kept as written otherwise. An error reading the workspace or a
source is the `ScanError` as `GraphError::Scan`, and an error reading a
living spec is the `SpecsError` as `GraphError::Specs`; each displays as
the error it holds.

#### Scenario: Nodes of the link graph fixture
- **WHEN** `build_link_graph` builds `crates/kernel/linter/tests/fixtures/link-graph/` with `decisions` and `openspec`
- **THEN** its nodes are exactly these, in id order:

| Id | Name | Location | Status | Public | Function |
|---|---|---|---|---|---|
| `adr:001` | `First decision` | `decisions/001-first.md` | `superseded` | false | false |
| `adr:002` | `Everything` | `decisions/002-everything.md` | `accepted` | false | false |
| `adr:003` | `Third decision` | `decisions/003-third.md` | `accepted` | false | false |
| `capability:alpha` | `alpha` | `openspec/specs/alpha/spec.md` | none | false | false |
| `capability:beta` | `beta` | `openspec/specs/beta/spec.md` | none | false | false |
| `group:tools` | `tools` | none | none | false | false |
| `requirement:alpha/adds-numbers` | `Adds Numbers` | `openspec/specs/alpha/spec.md` | none | false | false |
| `requirement:alpha/code-ownership` | `Code ownership` | `openspec/specs/alpha/spec.md` | none | false | false |
| `requirement:beta/code-ownership` | `Code ownership` | `openspec/specs/beta/spec.md` | none | false | false |
| `requirement:beta/formats-text` | `Formats text` | `openspec/specs/beta/spec.md` | none | false | false |
| `scenario:alpha/alpha-ownership` | `Alpha ownership` | `openspec/specs/alpha/spec.md` | none | false | false |
| `scenario:alpha/big-sums` | `Big sums` | `openspec/specs/alpha/spec.md` | none | false | false |
| `scenario:alpha/two-plus-two` | `Two plus two` | `openspec/specs/alpha/spec.md` | none | false | false |
| `scenario:beta/beta-ownership` | `Beta ownership` | `openspec/specs/beta/spec.md` | none | false | false |
| `scenario:beta/plain-text` | `Plain text` | `openspec/specs/beta/spec.md` | none | false | false |
| `file:crates/alpha/src/lib.rs` | `crates/alpha/src/lib.rs` | `crates/alpha/src/lib.rs` | none | false | false |
| `file:crates/alpha/src/shared.rs` | `crates/alpha/src/shared.rs` | `crates/alpha/src/shared.rs` | none | false | false |
| `file:crates/alpha/tests/adding.rs` | `crates/alpha/tests/adding.rs` | `crates/alpha/tests/adding.rs` | none | false | false |
| `file:crates/beta/src/lib.rs` | `crates/beta/src/lib.rs` | `crates/beta/src/lib.rs` | none | false | false |
| `item:crates/alpha/src/lib.rs::Total` | `Total` | `crates/alpha/src/lib.rs:16` | none | true | false |
| `item:crates/alpha/src/lib.rs::Total::value` | `Total::value` | `crates/alpha/src/lib.rs:22` | none | true | true |
| `item:crates/alpha/src/lib.rs::add` | `add` | `crates/alpha/src/lib.rs:11` | none | true | true |
| `item:crates/alpha/src/lib.rs::double` | `double` | `crates/alpha/src/lib.rs:30` | none | false | true |
| `item:crates/alpha/src/lib.rs::shared` | `shared` | `crates/alpha/src/lib.rs:5` | none | false | false |
| `item:crates/alpha/src/shared.rs::trim` | `trim` | `crates/alpha/src/shared.rs:6` | none | true | true |
| `item:crates/alpha/tests/adding.rs::helper` | `helper` | `crates/alpha/tests/adding.rs:20` | none | false | true |
| `item:crates/beta/src/lib.rs::format` | `format` | `crates/beta/src/lib.rs:7` | none | true | true |
| `test:crates/alpha/tests/adding.rs::any_sum` | `any_sum` | `crates/alpha/tests/adding.rs:27` | none | false | true |
| `test:crates/alpha/tests/adding.rs::big_sums_by_title` | `big_sums_by_title` | `crates/alpha/tests/adding.rs:15` | none | false | true |
| `test:crates/alpha/tests/adding.rs::two_plus_two` | `two_plus_two` | `crates/alpha/tests/adding.rs:7` | none | false | true |

#### Scenario: Edges of the link graph fixture
- **WHEN** `build_link_graph` builds `crates/kernel/linter/tests/fixtures/link-graph/` with `decisions` and `openspec`
- **THEN** its edges are exactly these, in this order:

| Kind | From | To | Location |
|---|---|---|---|
| `applies_to` | `adr:001` | `capability:alpha` | `decisions/001-first.md` |
| `applies_to` | `adr:001` | `group:tools` | `decisions/001-first.md` |
| `applies_to` | `adr:001` | `capability:ghost` | `decisions/001-first.md` |
| `governs` | `adr:001` | `capability:alpha` | `decisions/001-first.md` |
| `governs` | `adr:001` | `capability:ghost` | `decisions/001-first.md` |
| `supersedes` | `adr:003` | `adr:001` | `decisions/001-first.md` |
| `governs` | `adr:002` | `capability:alpha` | `decisions/002-everything.md` |
| `governs` | `adr:002` | `capability:beta` | `decisions/002-everything.md` |
| `applies_to` | `adr:003` | `group:tools` | `decisions/003-third.md` |
| `applies_to` | `adr:003` | `capability:beta` | `decisions/003-third.md` |
| `applies_to` | `adr:003` | `group:nobody` | `decisions/003-third.md` |
| `governs` | `adr:003` | `capability:alpha` | `decisions/003-third.md` |
| `governs` | `adr:003` | `capability:beta` | `decisions/003-third.md` |
| `supersedes` | `adr:7` | `adr:003` | `decisions/003-third.md` |
| `implements` | `file:crates/alpha/src/lib.rs` | `requirement:alpha/code-ownership` | `crates/alpha/src/lib.rs:3` |
| `implements` | `item:crates/alpha/src/lib.rs::add` | `requirement:alpha/adds-numbers` | `crates/alpha/src/lib.rs:9` |
| `governs` | `adr:002` | `item:crates/alpha/src/lib.rs::add` | `crates/alpha/src/lib.rs:10` |
| `implements` | `item:crates/alpha/src/lib.rs::Total::value` | `requirement:alpha/missing-requirement` | `crates/alpha/src/lib.rs:21` |
| `governs` | `adr:9` | `item:crates/alpha/src/lib.rs::double` | `crates/alpha/src/lib.rs:29` |
| `implements` | `item:crates/alpha/src/shared.rs::trim` | `requirement:beta/formats-text` | `crates/alpha/src/shared.rs:5` |
| `covers` | `test:crates/alpha/tests/adding.rs::two_plus_two` | `scenario:alpha/two-plus-two` | `crates/alpha/tests/adding.rs:5` |
| `covers` | `test:crates/alpha/tests/adding.rs::big_sums_by_title` | `scenario:alpha/Big sums` | `crates/alpha/tests/adding.rs:13` |
| `covers` | `item:crates/alpha/tests/adding.rs::helper` | `scenario:alpha/two-plus-two` | `crates/alpha/tests/adding.rs:19` |
| `covers` | `test:crates/alpha/tests/adding.rs::any_sum` | `scenario:alpha/big-sums` | `crates/alpha/tests/adding.rs:25` |
| `implements` | `item:crates/beta/src/lib.rs::format` | `requirement:beta/formats-text` | `crates/beta/src/lib.rs:5` |
| `implements` | `item:crates/beta/src/lib.rs::format` | `requirement:alpha/adds-numbers` | `crates/beta/src/lib.rs:6` |
| `owns` | `capability:alpha` | `file:crates/alpha/src/lib.rs` | `openspec/specs/alpha/spec.md` |
| `owns` | `capability:alpha` | `file:crates/alpha/src/shared.rs` | `openspec/specs/alpha/spec.md` |
| `owns` | `capability:alpha` | `file:crates/alpha/tests/adding.rs` | `openspec/specs/alpha/spec.md` |
| `owns` | `capability:beta` | `file:crates/alpha/src/shared.rs` | `openspec/specs/beta/spec.md` |
| `owns` | `capability:beta` | `file:crates/beta/src/lib.rs` | `openspec/specs/beta/spec.md` |

#### Scenario: Dangling edges of the link graph fixture
- **WHEN** `dangling` is read on the graph of the link graph fixture
- **THEN** it lists, in order, the edges to `capability:ghost` (`applies_to`, then `governs`), the `applies_to` edge to `group:nobody`, the `supersedes` edge from `adr:7`, the `implements` edge to `requirement:alpha/missing-requirement`, the `governs` edge from `adr:9` and the `covers` edge to `scenario:alpha/Big sums`

#### Scenario: Link graph rebuilds the same
- **WHEN** `build_link_graph` builds the link graph fixture twice
- **THEN** the two graphs are equal

#### Scenario: Link graph errors
- **WHEN** each project below, written under a temporary folder, is built
- **THEN** the result is as given:

| Project | Result |
|---|---|
| a `Cargo.toml` with no `[workspace]` table | a scan manifest error naming that `Cargo.toml` |
| a `Cargo.toml` that is a folder | a scan read error naming that `Cargo.toml` |
| no `Cargo.toml`, and one living spec `alpha` | a graph with the `Capability` node of `alpha` and no `File` node |
| a member whose `src/lib.rs` holds `fn main( {\n` | a scan parse error naming that `lib.rs` |
| a workspace whose `openspec/specs/alpha/spec.md` holds the bytes `0xff 0xfe` | a specs read error naming that `spec.md` |
| a workspace with one member, no `decisions` folder and no `openspec` folder | a graph with no `Adr`, `Capability` or `Group` node |
