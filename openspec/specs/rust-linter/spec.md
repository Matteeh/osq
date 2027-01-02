# rust-linter Specification

## Purpose
The linter kernel holds osq's lint gates over Rust crates. Its first gate keeps Node out of the Rust runtime, as ADR 026 requires.

## Requirements

### Requirement: Code ownership
<!-- source: crates/kernel/linter/** -->
The rust-linter capability SHALL own the `osq-kernel-linter` crate: its
manifest, its source, its tests and their fixtures.

#### Scenario: Linter crate ownership
- **WHEN** file ownership is resolved for the no-runtime-Node gate of the linter kernel
- **THEN** system maps `crates/kernel/linter/**` to rust-linter

### Requirement: Node spawns
`node_spawns(file, source)` SHALL return every place the Rust source text
`source` spawns Node, as a `NodeSpawn { file, line, program }` with `file`
as given, in source order. It parses `source` with `syn`, and a spawn is
a call whose function is a path ending in the segments `Command` and
`new`, such as `Command::new` or `std::process::Command::new`, whose first
argument is a string literal. That literal's value is the `program`. It
names Node when its last part, after the last `/` or `\`, with a trailing
`.exe` or `.cmd` removed, is exactly `node`, `npx` or `openspec`. `line`
is the 1-based line where the call's path starts. A call with any other
program, a program that is not a string literal, and a string outside
such a call are not spawns. A source that does not parse is
`ScanError::Parse` naming the file and the line `syn` reports.

#### Scenario: Spawned programs
- **WHEN** the source `fn main() {\n    let _ = std::process::Command::new(<program>).status();\n}\n` is scanned with each program below
- **THEN** the result is as given:

| Program | Result |
|---|---|
| `"node"` | a spawn of `node` at line 2 |
| `"npx"` | a spawn of `npx` at line 2 |
| `"openspec"` | a spawn of `openspec` at line 2 |
| `"/usr/bin/node"` | a spawn of `/usr/bin/node` at line 2 |
| `"node.exe"` | a spawn of `node.exe` at line 2 |
| `"C:\\tools\\npx.cmd"` | a spawn of `C:\tools\npx.cmd` at line 2 |
| `"nodemon"` | none |
| `"openspec-lsp"` | none |
| `"Node"` | none |
| `"git"` | none |
| `program` | none |

#### Scenario: Unparsable source
- **WHEN** the source `fn main( {\n` is scanned
- **THEN** the result is a parse error naming the file

### Requirement: Workspace Node spawns
`workspace_node_spawns(root)` SHALL scan the runtime code of every member
of the Cargo workspace at `root`: each `.rs` file under the member's
`src/` folder, at any depth, in byte order of their paths, members in the
order the root `Cargo.toml` lists them. It returns the `NodeSpawn` of
each, with `file` the path relative to `root` written with `/`. Tests,
examples, benches and build scripts are not runtime code, so the parity
tests may run the OpenSpec CLI. The members are the double-quoted strings
of the `members` array of the `[workspace]` table, which may span lines
and carry `#` comments. A manifest without that array, or with a member
holding `*`, is `ScanError::Manifest` naming the manifest. A file that
cannot be read or is not UTF-8 is `ScanError::Read` naming it.

#### Scenario: Fixture workspace
- **WHEN** `workspace_node_spawns` scans `crates/kernel/linter/tests/fixtures/node-spawn/`
- **THEN** it returns exactly these spawns, in this order:

| File | Line | Program |
|---|---|---|
| `crates/spawner/src/lib.rs` | 9 | `node` |
| `crates/spawner/src/lib.rs` | 14 | `/usr/local/bin/npx` |
| `crates/spawner/src/run/mod.rs` | 5 | `openspec.cmd` |

#### Scenario: Workspace scan errors
- **WHEN** each workspace below, written under a temporary folder, is scanned
- **THEN** the result is as given:

| Workspace | Result |
|---|---|
| a `Cargo.toml` with no `[workspace]` table | a manifest error naming that `Cargo.toml` |
| a `Cargo.toml` whose members are `["crates/*"]` | a manifest error naming that `Cargo.toml` |
| a member whose `src/lib.rs` holds the bytes `0xff 0xfe` | a read error naming that `lib.rs` |

### Requirement: No runtime Node
No crate of this repository's Rust workspace SHALL spawn Node at runtime.
A corpus test runs `workspace_node_spawns` on the repository root and
fails, naming each file, line and program, when it finds any spawn, so
`sh scripts/verify-rust.sh` blocks a change that adds one. Its fast
counterpart is "Fixture workspace".

#### Scenario: Workspace spawns no Node
- **WHEN** `workspace_node_spawns` scans this repository's root
- **THEN** it returns no spawn

### Requirement: Code tags
`code_tags(file, source)` SHALL parse the Rust source text `source` with
`syn` and return its `CodeTags`: the tags of the file itself and every
item it declares, as a `CodeItem { name, line, public, function, test,
tags }`, in source order. A source that does not parse is
`ScanError::Parse` naming `file` and the line `syn` reports.

The items are the functions, structs, enums, unions, traits, type
aliases, constants, statics and modules declared at the top of the file
or inside an inline module, and the functions and constants inside an
`impl` block or a trait. An item inside an inline module is named
`<module>::<name>`. A trait's function is named `<Trait>::<name>`. An
`impl` block's item is named `<Type>::<name>`, or `<<Type> as
<Trait>>::<name>` in a trait `impl`, where `<Type>` and `<Trait>` are the
last segment of the self type's and the trait's paths, and `<Type>` is
`_` when the self type is not a path. `line` is the line of the item's
name. An item is `public` when it, or the trait that declares it, is
declared with a bare `pub`. An item is a `function` when it is a
function, at the top of the file, in an inline module, in an `impl`
block or in a trait. A function is a `test` when one of its
attributes is a path whose last segment is `test`, such as `#[test]` or
`#[tokio::test]`. Items inside a function body and the bodies of
`macro_rules!` definitions are not read. In any other macro invoked at
item level, such as `proptest!`, each `fn <name>` among the macro's
top-level tokens is a function that is never public, and the `#[...]`
attributes directly before it, with only `pub`, `async`, `const` or
`unsafe` between, are its attributes.

A tag is a line of a doc attribute, written as `///`, `//!` or
`#[doc = "..."]`, whose text, trimmed, starts with `Implements:`,
`Covers:` or `Adr:`. Its `kind` is that word, its `target` is the trimmed
rest of the line, and its `line` is the line where its attribute starts.
An item's outer doc attributes give its tags; the inner doc attributes of
the file and of each inline module give the file's tags. A line that
names a tag word anywhere else is not a tag.

#### Scenario: Items of the tags fixture
- **WHEN** `code_tags` reads `crates/kernel/linter/tests/fixtures/code-tags/lib.rs`
- **THEN** its file tags are `Implements` `tools/file-level` at line 3 and `Implements` `tools/inner-module` at line 77, and its items are, in order:

| Name | Line | Public | Function | Test | Tags |
|---|---|---|---|---|---|
| `declared` | 6 | false | false | false | none |
| `add` | 12 | true | true | false | `Implements` `tools/adds-numbers` at 10, `Adr` `22` at 11 |
| `helper` | 19 | false | true | false | none |
| `Total` | 22 | true | false | false | none |
| `Total::value` | 28 | true | true | false | `Implements` `tools/reads-totals` at 27 |
| `Total::reset` | 33 | false | true | false | none |
| `<Total as Display>::fmt` | 40 | false | true | false | none |
| `<_ as Named>::name` | 47 | false | true | false | none |
| `Named` | 53 | true | false | false | none |
| `Named::name` | 57 | true | true | false | `Implements` `tools/names` at 56 |
| `Kind` | 61 | true | false | false | none |
| `Alias` | 67 | true | false | false | none |
| `LIMIT` | 70 | true | false | false | none |
| `COUNTER` | 73 | false | false | false | none |
| `inner` | 76 | true | false | false | none |
| `inner::double` | 82 | false | true | false | `Implements` `tools/doubles` at 81, `Adr` `9` at 81 |
| `two_plus_two` | 91 | false | true | true | `Covers` `tools/two-plus-two` at 89 |
| `later_sums` | 97 | false | true | true | `Covers` `tools/later-sums` at 95 |
| `any_sum` | 106 | false | true | true | `Covers` `tools/any-sum` at 104 |
| `mention` | 120 | true | true | false | none |

#### Scenario: Unparsable tag source
- **WHEN** `code_tags` reads the source `fn main( {\n` as `src/lib.rs`
- **THEN** the result is a parse error naming `src/lib.rs`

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

### Requirement: Live link graph
`build_link_graph` SHALL build this repository's link graph with
`decisions` and `openspec`, and every tag in its Rust files SHALL become
an edge. A corpus test checks that the graph has one `Adr` node per ADR
`read_decisions` reads and one `Capability` node per folder under
`openspec/specs` with a `spec.md`, and that, over the files of its `File`
nodes, the `implements` edges with a location number the lines that,
trimmed, start with `/// Implements:` or `//! Implements:`, the `covers`
edges the lines that start with `/// Covers:`, and the `governs` edges to
an `Item`, `Test` or `File` node the lines that start with `/// Adr:` or
`//! Adr:`. On a mismatch it names each file whose counts differ. Its
fast counterparts are "Items of the tags fixture" and "Edges of the link
graph fixture".

#### Scenario: Live tags become edges
- **WHEN** `build_link_graph` builds this repository's root
- **THEN** it succeeds, its `Adr` and `Capability` nodes match the decisions and living specs, and its tag edges match the tag lines of its files, with at least one `implements` and one `covers` edge

### Requirement: Link gates
The linter kernel SHALL hold four link rules, each a core `Rule` over the
link graph, for the rules ADR 024 section 3 lists as holding for the
repository as a whole. Every finding names the rule, the node it is
about, the place in the files that states it and one fix. The rules are:

- `owned-once`, the unit struct `OwnedOnce`: for each `File` node, in id
  order, one finding at the file's location when no `owns` edge reaches
  it, with the message `owned by no capability` and the fix `Add the
  file to one capability's Code ownership globs.`, and one when two or
  more do, with the message `owned by <capabilities>`, the owning
  capability names joined by `, ` in edge order, and the fix `Keep the
  file in one capability's Code ownership globs.`
- `complete-capabilities`, the struct `CompleteCapabilities` holding the
  capabilities in scope as `ScopedCapability { name, purpose }`, with
  `purpose` true when that capability's living spec has a Purpose: for
  each scoped capability, in the order held, that has a `Capability`
  node, at that node's location and in this order, a finding with the
  message `<name> has no Purpose` and the fix `Write a Purpose section
  in the capability's spec.md.` when `purpose` is false, one with the
  message `<name> has no requirement` and the fix `Add a requirement to
  the capability's spec.md.` when no `Requirement` node's key starts
  with `<name>/`, and one with the message `<name> owns no file` and the
  fix `Add a Code ownership requirement whose globs cover the
  capability's files.` when no `owns` edge leaves it.
- `live-references`, the unit struct `LiveReferences`: for each edge, in
  added order, whose kind is below, one finding at the edge's location
  when the end it names has no node, with the message `<word> names
  <id>, which does not exist`, or when that end is an ADR whose status
  is not `accepted`, with the message `<word> names <id>, which is
  <status>`. The finding is about the edge's other end. `governs` edges
  to a `Capability` node come from `applies_to` and are not checked, nor
  are edges of other kinds.

| Kind | Named end | Word | Fix |
|---|---|---|---|
| `applies_to` | `to` | `applies_to` | `Name a living capability, or a group as group:<name>.` |
| `supersedes` | `from` | `superseded_by` | `Name an accepted ADR.` |
| `governs` | `from` | `Adr: tag` | `Name an accepted ADR.` |
| `implements` | `to` | `Implements: tag` | `Name a living requirement as <capability>/<requirement name in kebab-case>.` |
| `covers` | `to` | `Covers: tag` | `Name a living scenario as <capability>/<scenario name in kebab-case>.` |

- `tagged-functions`, the unit struct `TaggedFunctions`: for each `Item`
  node, in id order, that is public and a function, whose location's
  file has a folder named `src` and none named `tests`, and from which
  no `implements` edge leaves, one finding at the item's location with
  the message `public function <name> has no Implements: tag` and the
  fix `End its doc with Implements: <capability>/<requirement name in
  kebab-case>.`

`link_gates(root, decisions, openspec, group)` SHALL build the link graph
with `build_link_graph`, scope `complete-capabilities` to the
`Capability` nodes, in id order, whose sidecar group in `read_decisions`
is `group`, reading each one's Purpose with `read_living_spec`, and
return `run_rules` over the four rules in the order above. An error
building the graph or reading a living spec is the `GraphError` it gives.

`change_link_gates(root, decisions, openspec, group, change)` SHALL do
the same for a change in flight, whose folder is `change` joined onto
`root`. Before the rules run, it reads each `spec.md` directly under the
change's `specs` folder with `read_delta`, the folder's name being the
capability, and adds to the graph a `Requirement` node for each
requirement the delta ADDS or MODIFIES and each name it RENAMES to, and a
`Scenario` node for each scenario of an ADDED or MODIFIED requirement,
keyed `<capability>/<tag id of the name>`, so a tag naming what the
change adds is live. A node already in the graph is kept. A change with
no `specs` folder adds nothing, and a delta that cannot be read is the
`GraphError::Specs` it gives.

#### Scenario: Findings of the link gates fixture
- **WHEN** `link_gates` runs on `crates/kernel/linter/tests/fixtures/link-gates/` with `decisions`, `openspec` and the group `tools`
- **THEN** it returns exactly these findings, in this order:

| Rule | Node | Display | Fix |
|---|---|---|---|
| `owned-once` | `file:crates/alpha/src/shared.rs` | `crates/alpha/src/shared.rs: owned by alpha, beta` | `Keep the file in one capability's Code ownership globs.` |
| `owned-once` | `file:crates/beta/src/lib.rs` | `crates/beta/src/lib.rs: owned by no capability` | `Add the file to one capability's Code ownership globs.` |
| `complete-capabilities` | `capability:beta` | `openspec/specs/beta/spec.md: beta has no Purpose` | `Write a Purpose section in the capability's spec.md.` |
| `complete-capabilities` | `capability:gamma` | `openspec/specs/gamma/spec.md: gamma has no requirement` | `Add a requirement to the capability's spec.md.` |
| `complete-capabilities` | `capability:gamma` | `openspec/specs/gamma/spec.md: gamma owns no file` | `Add a Code ownership requirement whose globs cover the capability's files.` |
| `live-references` | `adr:001` | `decisions/001-tools.md: applies_to names capability:ghost, which does not exist` | `Name a living capability, or a group as group:<name>.` |
| `live-references` | `adr:002` | `decisions/002-old.md: superseded_by names adr:003, which is proposed` | `Name an accepted ADR.` |
| `live-references` | `item:crates/alpha/src/lib.rs::add` | `crates/alpha/src/lib.rs:8: Adr: tag names adr:002, which is superseded` | `Name an accepted ADR.` |
| `live-references` | `item:crates/alpha/src/lib.rs::Total::value` | `crates/alpha/src/lib.rs:24: Implements: tag names requirement:alpha/reads-totals, which does not exist` | `Name a living requirement as <capability>/<requirement name in kebab-case>.` |
| `live-references` | `test:crates/alpha/tests/adding.rs::two_plus_two_by_title` | `crates/alpha/tests/adding.rs:13: Covers: tag names scenario:alpha/Two plus two, which does not exist` | `Name a living scenario as <capability>/<scenario name in kebab-case>.` |
| `live-references` | `item:crates/beta/src/lib.rs::format` | `crates/beta/src/lib.rs:6: Adr: tag names adr:9, which does not exist` | `Name an accepted ADR.` |
| `tagged-functions` | `item:crates/alpha/src/lib.rs::Total::reset` | `crates/alpha/src/lib.rs:30: public function Total::reset has no Implements: tag` | `End its doc with Implements: <capability>/<requirement name in kebab-case>.` |
| `tagged-functions` | `item:crates/alpha/src/lib.rs::subtract` | `crates/alpha/src/lib.rs:14: public function subtract has no Implements: tag` | `End its doc with Implements: <capability>/<requirement name in kebab-case>.` |

#### Scenario: Link gates in another group
- **WHEN** `link_gates` runs on the link gates fixture with the group `other`
- **THEN** its only `complete-capabilities` finding is about `capability:notes`, displayed as `openspec/specs/notes/spec.md: notes owns no file`, and its `owned-once`, `live-references` and `tagged-functions` findings are those of "Findings of the link gates fixture", in the same order

#### Scenario: Link gate errors
- **WHEN** `link_gates` runs on a temporary project whose `Cargo.toml` has no `[workspace]` table
- **THEN** the result is a scan manifest error naming that `Cargo.toml`

#### Scenario: Findings of the link gates change fixture
- **WHEN** `link_gates` runs on `crates/kernel/linter/tests/fixtures/link-gates-change/` with `decisions`, `openspec` and the group `tools`
- **THEN** it returns exactly these `live-references` findings, in this order, and no other finding:

| Node | Display |
|---|---|
| `item:crates/delta/src/lib.rs::read` | `crates/delta/src/lib.rs:12: Implements: tag names requirement:delta/reads-totals, which does not exist` |
| `item:crates/delta/src/lib.rs::clear` | `crates/delta/src/lib.rs:19: Implements: tag names requirement:delta/clears-totals, which does not exist` |
| `item:crates/delta/src/lib.rs::sum` | `crates/delta/src/lib.rs:26: Implements: tag names requirement:delta/sums-lists, which does not exist` |
| `test:crates/delta/tests/totals.rs::zero_plus_two` | `crates/delta/tests/totals.rs:11: Covers: tag names scenario:delta/zero-plus-two, which does not exist` |
| `test:crates/delta/tests/totals.rs::read_after_add` | `crates/delta/tests/totals.rs:17: Covers: tag names scenario:delta/read-after-add, which does not exist` |

#### Scenario: Link gates with a change
- **WHEN** `change_link_gates` runs on the link gates change fixture with `decisions`, `openspec`, the group `tools` and the change `openspec/changes/001-totals`
- **THEN** it returns exactly one finding, the `live-references` finding about `item:crates/delta/src/lib.rs::sum` from "Findings of the link gates change fixture"

#### Scenario: Link gates with a change that has no specs
- **WHEN** `change_link_gates` runs on the link gates change fixture with the change `openspec/changes/002-missing`, which does not exist
- **THEN** it returns the findings of "Findings of the link gates change fixture", in the same order

### Requirement: Live link gates
This repository's Rust crates SHALL break none of the four link rules. A
corpus test runs the gates on the repository root with `decisions`,
`openspec` and the group `rust`: `change_link_gates` with the folder the
`OSQ_CHANGE` environment variable names when it is set and not empty, as
osq sets it for every verify of a change, and `link_gates` otherwise. It
fails, printing each finding with its fix, when they return any finding,
`owned-once` included, so `sh scripts/verify-rust.sh` blocks a change that
breaks a rule, while a tag naming what the change itself adds, and a file
of a capability the change creates, pass. Every repository gate that a
change's verify runs takes the change in flight as an input in the same
way, so a change never fails a gate over something its own delta fixes.
Its fast counterparts are "Findings of the link gates fixture", "Link
gates with a change" and "A change moves ownership to a new capability".

#### Scenario: Repository passes the link gates
- **WHEN** the link gates run on this repository's root with the group `rust`, and with the change `OSQ_CHANGE` names when it is set
- **THEN** they succeed and return no finding of any rule

### Requirement: Change ownership
`change_link_gates` SHALL build the link graph with the Code ownership the
change in flight gives, so the files of a capability the change creates are
owned during its own run. Before the `owns` edges are added, it reads each
`spec.md` directly under the change's `specs` folder with `read_delta`, the
folder's name being the capability. A capability whose delta ADDS or
MODIFIES a requirement named `Code ownership` owns the globs `code_ownership`
reads from that requirement's text in place of its living globs, whether or
not it has a living spec. A capability whose delta REMOVES a requirement
named `Code ownership`, and neither adds nor modifies one, owns no globs
during the change's run, as archive will leave it. Every other capability
keeps the globs
`read_capability_ownership` gives it. The `owns` edges are then added as
step 4 of "Link graph build" says, one capability at a time in byte order of
the names, each edge at `<openspec>/specs/<capability>/spec.md` with no
line. `link_gates` and `build_link_graph` keep the living globs only.

#### Scenario: Findings of the link gates ownership fixture
- **WHEN** `link_gates` runs on `crates/kernel/linter/tests/fixtures/link-gates-ownership/` with `decisions`, `openspec` and the group `tools`
- **THEN** it returns exactly one finding: rule `owned-once`, node `file:crates/fresh/src/lib.rs`, display `crates/fresh/src/lib.rs: owned by no capability`, fix `Add the file to one capability's Code ownership globs.`

#### Scenario: A change moves ownership to a new capability
- **WHEN** `change_link_gates` runs on the link gates ownership fixture with `decisions`, `openspec`, the group `tools` and the change `openspec/changes/001-split`, whose `keep` delta MODIFIES `Code ownership` to `crates/keep/**` and whose `split` delta ADDS `Code ownership` with `crates/split/**` after another requirement
- **THEN** it returns exactly the one finding of "Findings of the link gates ownership fixture"

#### Scenario: A new capability's ownership overlaps a living one
- **WHEN** `change_link_gates` runs on the link gates ownership fixture with `decisions`, `openspec`, the group `tools` and the change `openspec/changes/002-fresh`, whose `fresh` delta ADDS `Code ownership` with `crates/fresh/**` and `crates/keep/src/lib.rs`
- **THEN** it returns exactly one finding: rule `owned-once`, node `file:crates/keep/src/lib.rs`, display `crates/keep/src/lib.rs: owned by fresh, keep`, fix `Keep the file in one capability's Code ownership globs.`

#### Scenario: A change removes a capability's ownership
- **WHEN** `change_link_gates` runs on the link gates ownership fixture with `decisions`, `openspec`, the group `tools` and the change `openspec/changes/003-retire`, whose `keep` delta REMOVES `Code ownership` and whose `fresh` delta ADDS `Code ownership` with `crates/fresh/**`, `crates/keep/**` and `crates/split/**`
- **THEN** it returns no finding

#### Scenario: Removed ownership with no new owner
- **WHEN** `change_link_gates` runs on the link gates ownership fixture with the change `openspec/changes/004-orphan`, whose `keep` delta REMOVES `Code ownership` and which has no other delta
- **THEN** it returns exactly three `owned-once` findings, one each for `crates/fresh/src/lib.rs`, `crates/keep/src/lib.rs` and `crates/split/src/lib.rs`, each displayed `<path>: owned by no capability`

### Requirement: Mutant skips
`mutant_skips(file, source)` SHALL return every attribute in the Rust
source text `source` that tells cargo-mutants to skip an item, as a
`MutantSkip { file, line, reason }` with `file` as given, in source order.
It parses `source` with `syn` and visits every attribute, at any depth. A
skip is an attribute whose path is `mutants::skip`, or whose path is
`cfg_attr` and whose arguments hold the path `mutants::skip`, such as
`#[cfg_attr(docsrs, mutants::skip)]`. `line` is the 1-based line of the
attribute's `#`. Text in a string or a comment is not a skip.

`reason: Option<String>` comes from the lines directly above `line`: walk
up while a line, with leading whitespace removed, starts with `//` or `#[`.
The first of those lines that is a comment, `///` or `//`, whose text after
the slashes and leading whitespace starts with `equivalent mutant:` gives
the reason: the rest of that line, trimmed. With no such line, or an empty
rest, `reason` is `None`. An empty line ends the walk. A source that does
not parse is `ScanError::Parse` naming the file and the line `syn` reports.

#### Scenario: Skips and their reasons
- **WHEN** `mutant_skips` scans the row's source, written with `\n` escapes, as `a.rs`
- **THEN** the result is the row's skips, each as line and reason:

| Source | Skips |
|---|---|
| `// equivalent mutant: x is always y.\n#[cfg_attr(docsrs, mutants::skip)]\nfn f() {}\n` | line 2, `x is always y.` |
| `/// Doc.\n///\n/// equivalent mutant: same value.\n#[cfg_attr(docsrs, mutants::skip)]\nfn f() {}\n` | line 4, `same value.` |
| `// equivalent mutant: r.\n#[inline]\n#[cfg_attr(docsrs, mutants::skip)]\nfn f() {}\n` | line 3, `r.` |
| `impl S {\n    // equivalent mutant: r.\n    #[mutants::skip]\n    fn f(&self) {}\n}\n` | line 3, `r.` |
| `/// Doc.\n#[cfg_attr(docsrs, mutants::skip)]\nfn f() {}\n` | line 2, none |
| `// equivalent mutant: r.\n\n#[cfg_attr(docsrs, mutants::skip)]\nfn f() {}\n` | line 3, none |
| `// equivalent mutant:\n#[mutants::skip]\nfn f() {}\n` | line 2, none |
| `// Equivalent mutant: r.\n#[mutants::skip]\nfn f() {}\n` | line 2, none |
| `#[cfg_attr(docsrs, doc(hidden))]\nfn f() {}\n` | none |
| `// mutants::skip\nfn f() -> &'static str { "mutants::skip" }\n` | none |

#### Scenario: Unparsable skip source
- **WHEN** the source `fn main( {\n` is scanned as `a.rs`
- **THEN** the result is a parse error naming `a.rs`

### Requirement: Workspace mutant skips
`workspace_mutant_skips(root)` SHALL scan the same files as
`workspace_node_spawns`, each `.rs` file under each workspace member's
`src/` folder in the same order, with the same `ScanError::Manifest` and
`ScanError::Read` errors, and return the `MutantSkip` of each, with `file`
the path relative to `root` written with `/`.

#### Scenario: Skips across a workspace
- **WHEN** `workspace_mutant_skips` scans a temporary folder whose `Cargo.toml` is `[workspace]\nmembers = ["crates/b", "crates/a"]\n`, with `crates/a/src/lib.rs` holding `#[mutants::skip]\nfn f() {}\n`, `crates/a/tests/t.rs` holding `#[mutants::skip]\nfn t() {}\n`, and `crates/b/src/x/mod.rs` holding `// equivalent mutant: r.\n#[mutants::skip]\nfn g() {}\n`
- **THEN** it returns, in this order, a skip in `crates/b/src/x/mod.rs` at line 2 with the reason `r.`, and a skip in `crates/a/src/lib.rs` at line 1 with no reason

### Requirement: Mutant skips name reasons
Every skip that `workspace_mutant_skips` finds in this repository's Rust
workspace SHALL carry a reason. A corpus test runs it on the repository
root and fails, naming each `<file>:<line>` without a reason, so
`sh scripts/verify-rust.sh` blocks a change that adds an unexplained skip.
Its fast counterparts are "Skips and their reasons" and "Skips across a
workspace".

#### Scenario: Workspace skips carry reasons
- **WHEN** `workspace_mutant_skips` scans this repository's root
- **THEN** every skip it returns has a reason

### Requirement: Unbounded test children
`unbounded_children(file, text)` SHALL return every line of `text` that
holds a child command which never ends on its own, as an
`UnboundedChild { file, line, form }` with `file` as given, `line`
1-based, in line order and, within a line, in the order of the forms
below. The forms, each given by its `form` text, are:

1. `while :`, when the line contains `while :`;
2. `while true`, when the line contains `while true`;
3. `sleep infinity`, when the line contains `sleep infinity`;
4. `tail -f`, when the line contains `tail -f`;
5. `setInterval(() => {})`, when the line with every whitespace character
   removed contains `setInterval(()=>{}`;
6. `core.fsmonitor sleep`, when the line contains `core.fsmonitor` and,
   after it, `"sleep ` or `'sleep `: git runs the hook with two more
   arguments, and `sleep` adds every argument it gets, so the hook sleeps
   for years.

The scan reads text only; it does not parse the file, so it reads Rust,
shell and JavaScript alike.

#### Scenario: Child command forms
- **WHEN** `unbounded_children` reads the row's text, written with `\n` escapes, as `t.rs`
- **THEN** it returns the row's findings, each as line and form:

| Text | Findings |
|---|---|
| `"trap '' TERM; while :; do :; done"` | line 1, `while :` |
| `a\nwhile true; do sleep 1; done\n` | line 2, `while true` |
| `sleep infinity` | line 1, `sleep infinity` |
| `tail -f log.txt` | line 1, `tail -f` |
| `node -e "setInterval(()=>{}, 1000)"` | line 1, `setInterval(() => {})` |
| `setInterval( () =>  { }, 50);` | line 1, `setInterval(() => {})` |
| `while :; do tail -f x; done` | line 1, `while :`, then line 1, `tail -f` |
| `&["config", "core.fsmonitor", "sleep 30"],` | line 1, `core.fsmonitor sleep` |
| `git config core.fsmonitor 'sleep 2'` | line 1, `core.fsmonitor sleep` |
| `"trap '' TERM; echo started; sleep 2"` | none |
| `i=0; while [ "$i" -lt 20 ]; do sleep 0.1; i=$((i + 1)); done` | none |
| `setTimeout(() => {}, 10000);` | none |
| `setInterval(tick, 1000);` | none |
| `enabled = "yes"` | none |
| `"core.fsmonitor", "sh -c 'echo $$ > p; exec sleep 30' sh"` | none |
| `"sleep 30", "core.fsmonitor"` | none |

### Requirement: Workspace test children
`workspace_unbounded_children(root)` SHALL scan the test files of every
member of the Cargo workspace at `root`, members read and ordered as
`workspace_node_spawns` reads them: each file under the member's `tests/`
folder, at any depth, in byte order of their paths, whose name ends in
`.rs`, `.sh`, `.js`, `.mjs`, `.cjs` or `.ts`, or holds no `.`. Each file is
read as UTF-8 with invalid bytes replaced. It returns the `UnboundedChild`
of each, with `file` the path relative to `root` written with `/`. A
manifest without a members array is `ScanError::Manifest`, and a file that
cannot be read is `ScanError::Read` naming it.

#### Scenario: Test children across a workspace
- **WHEN** `workspace_unbounded_children` scans a temporary folder whose `Cargo.toml` is `[workspace]\nmembers = ["crates/b", "crates/a"]\n`, with `crates/a/tests/t.rs` holding `"sleep infinity"\n`, `crates/a/tests/fixtures/data.json` holding `"tail -f x"\n`, `crates/a/src/lib.rs` holding `// while :\n`, `crates/b/tests/fixtures/bin/fake` holding `#!/bin/sh\nwhile true; do :; done\n`, and `crates/b/tests/ok.rs` holding `"sleep 2"\n`
- **THEN** it returns, in this order, `crates/b/tests/fixtures/bin/fake` line 2 `while true`, then `crates/a/tests/t.rs` line 1 `sleep infinity`

### Requirement: Test children end on their own
No test file of this repository's Rust workspace SHALL start a child that
never ends on its own: a test that needs a child to outlive a signal uses
one that still ends within seconds, such as `sleep 2` or a counted loop. A
corpus test runs `workspace_unbounded_children` on the repository root and
fails, naming each `<file>:<line>: <form>`, so `sh scripts/verify-rust.sh`
blocks a change that adds one. Its fast counterparts are "Child command
forms" and "Test children across a workspace"; their own test files build
each form from two string pieces so they hold none of the forms.

#### Scenario: Workspace test children end
- **WHEN** `workspace_unbounded_children` scans this repository's root
- **THEN** it returns no finding

### Requirement: Async runtime gate
`workspace_async_runtimes(root) -> Result<Vec<AsyncDependency>,
ScanError>` SHALL name every core, kernel or feature crate of the workspace
at `root` that depends on an async runtime, as ADR 032 section 1 forbids.
The runtimes SHALL be the packages `tokio`, `async-std` and `smol`, from one
list in the linter, whatever their version or features. A member is a core,
kernel or feature crate when its path, as the root `Cargo.toml`'s
`[workspace] members` lists it, starts with `crates/core`, `crates/kernel/`
or `crates/features/`; any other member, such as one under `crates/apps/`,
SHALL be allowed. A member depends on a runtime when the root's
`Cargo.lock` reaches the runtime from the member's package, through each
`[[package]]` entry's `dependencies`, directly or through any number of
packages.

Each `AsyncDependency` SHALL give the member's package name and the path of
package names from it to the runtime, sorted by member name. A missing or
unreadable `Cargo.lock` or manifest SHALL be a `ScanError` naming the file.
A corpus test SHALL run it on this repository and fail listing each
dependency as `<member>: <name> -> ... -> <runtime>`.

#### Scenario: Async runtimes in fixture workspaces
- **WHEN** `workspace_async_runtimes` reads each row's fixture workspace under `tests/fixtures/async-runtime/`, each a root `Cargo.toml` and a `Cargo.lock` with the row's members and packages
- **THEN** it gives the row's dependencies:

| Fixture | Members and lock | Dependencies |
|---|---|---|
| `clean` | `crates/core` as `osq-core` and `crates/kernel/vcs` as `osq-kernel-vcs`, which depends on `serde_json` | none |
| `direct` | `crates/kernel/loop` as `osq-kernel-loop`, which depends on `tokio` | `osq-kernel-loop: osq-kernel-loop -> tokio` |
| `transitive` | `crates/features/run` as `osq-feature-run`, which depends on `helper`, which depends on `smol` | `osq-feature-run: osq-feature-run -> helper -> smol` |
| `app` | `crates/apps/server` as `osq-server`, which depends on `tokio`, and `crates/core` as `osq-core` | none |
| `no-lock` | a root `Cargo.toml` and no `Cargo.lock` | a `ScanError` naming `Cargo.lock` |

#### Scenario: The workspace has no async runtime below the server
- **WHEN** the corpus test runs `workspace_async_runtimes` on this repository
- **THEN** it gives no dependencies

### Requirement: Append calls
`append_calls(file, source)` SHALL return every method call in the Rust
source text `source` that opens a file to append, as an `AppendCall {
file, line }` with `file` as given, in source order. It parses `source`
with `syn` and visits every expression, at any depth. An append call is a
method call named `append` with exactly one argument, the literal `true`,
such as `OpenOptions::new().append(true)`. `line` is the 1-based line of
the method's name. Text in a string or a comment is not a call. A source
that does not parse is `ScanError::Parse` naming the file and the line
`syn` reports.

#### Scenario: Append calls in source
- **WHEN** `append_calls` scans the row's source, written with `\n` escapes, as `a.rs`
- **THEN** the result is the row's lines:

| Source | Lines |
|---|---|
| `fn f() { let _ = std::fs::OpenOptions::new().append(true).open("x"); }\n` | 1 |
| `fn f() {\n    let mut o = std::fs::OpenOptions::new();\n    o.append(true);\n}\n` | 3 |
| `fn f() { let _ = std::fs::OpenOptions::new().append(false); }\n` | none |
| `fn f() { let _ = "o.append(true)"; }\n// o.append(true)\n` | none |
| `fn f() { v.append(&mut w); }\n` | none |

### Requirement: Workspace append calls
`workspace_append_calls(root)` SHALL scan the runtime code of every member
of the Cargo workspace at `root` as rust-linter "Workspace Node spawns"
does, with the same errors, and return the `AppendCall` of each file
outside `crates/kernel/storage/src/`, with `file` relative to `root`
written with `/`. The storage kernel owns `append_line`, so its own files
may append.

#### Scenario: Fixture workspace appends
- **WHEN** `workspace_append_calls` scans `crates/kernel/linter/tests/fixtures/appends/`, whose members `crates/kernel/storage` and `crates/other` each hold one append call in `src/lib.rs` at line 5
- **THEN** it returns exactly one call, `crates/other/src/lib.rs` at line 5

### Requirement: Appends go through storage
This repository's runtime code SHALL append to files only through the
storage kernel's `append_line`: `workspace_append_calls` over the
repository's root finds none, so a new direct append fails
`sh scripts/verify-rust.sh`.

#### Scenario: Workspace appends only in storage
- **WHEN** the corpus test runs `workspace_append_calls` on this repository's root
- **THEN** it finds no call, and a failure lists each one as `<file>:<line>`

### Requirement: Direct dependents
`workspace_direct_dependents(root: &Path, package: &str) ->
Result<Vec<String>, ScanError>` in `osq-kernel-linter` SHALL give the
package name of every member of the workspace at `root`, in any layer,
whose `[[package]]` entry in the root's `Cargo.lock` lists `package` in its
`dependencies`, whatever its version, sorted by name. A package reached
only through another package SHALL not count. It reads the members and the
lock as rust-linter "Async runtime gate" does, with the same `ScanError`
for a missing or unreadable `Cargo.lock` or manifest. A corpus test SHALL
run it on this repository for `notify` and fail unless it gives
`osq-kernel-loop` alone, as rust-loop "Notify in the loop only" says.

#### Scenario: Direct dependents in fixture workspaces
- **WHEN** `workspace_direct_dependents` reads each row's fixture workspace under `tests/fixtures/async-runtime/`, those of rust-linter "Async runtime gate", for the row's package
- **THEN** it gives the row's result:

| Fixture | Package | Result |
|---|---|---|
| `clean` | `serde_json` | `osq-kernel-vcs` |
| `clean` | `tokio` | none |
| `direct` | `tokio` | `osq-kernel-loop` |
| `transitive` | `helper` | `osq-feature-run` |
| `transitive` | `smol` | none |
| `app` | `tokio` | `osq-server` |
| `no-lock` | `tokio` | a `ScanError` naming `Cargo.lock` |

#### Scenario: Only the loop depends on notify in the workspace
- **WHEN** the corpus test runs `workspace_direct_dependents` on this repository for `notify`
- **THEN** it gives `osq-kernel-loop` alone

### Requirement: Crate layer gate
`workspace_crate_layers(root: &Path) -> Result<Vec<CrateFinding>,
ScanError>` in `osq-kernel-linter` SHALL give one finding for each way a
member of the workspace at `root` breaks ADR 022's layers or ADR 023's
inherited lints. It reads the members and the root's `Cargo.lock` as
rust-linter "Async runtime gate" does, with the same `ScanError` for a
missing or unreadable `Cargo.lock` or manifest.

A member's layer comes from its path as `[workspace] members` lists it:
`crates/core` is core, a path starting `crates/kernel/` is kernel,
`crates/features/` is feature and `crates/apps/` is app, ranked in that
order from lowest to highest. A member under none of them gets a no-layer
finding, and its dependencies are not judged.

A member depends on a package when its `[[package]]` entry in the lock
lists the package in `dependencies`, whatever the version, so normal, dev
and build dependencies all count. A dependency on a package that is no
member is allowed. A dependency on a member of the same or a higher layer is
a finding, but a kernel member depending on a kernel member is allowed, and
a dependency on a member with no layer is not judged. The server's place is
the one exception, as "Server in the crate layers" says.

A member inherits the lints when its own `Cargo.toml`, comments left out,
holds `workspace = true` in its `[lints]` table, or the line
`lints.workspace = true` before any table, with any spacing around `=`. Any
other member gets a lints finding.

Each `CrateFinding` SHALL give the member's package name and the problem,
and its display SHALL be the row's line:

| Problem | Line |
|---|---|
| no layer | `<member>: <member path> is under no layer folder` |
| dependency | `<member> (<layer>) depends on <package> (<its layer>)` |
| lints | `<member>: Cargo.toml does not inherit the workspace lints` |

where a layer is written `core`, `kernel`, `feature` or `app`. Findings are
sorted by member name; one member's come as no layer, then dependencies by
package name, then lints. A corpus test SHALL run it on this repository and
fail listing each finding's line.

#### Scenario: Crate layers in fixture workspaces
- **WHEN** `workspace_crate_layers` reads each row's fixture workspace under `tests/fixtures/crate-layers/`, each a root `Cargo.toml`, a `Cargo.lock` and one `Cargo.toml` per member, every member inheriting the lints through a `[lints]` table unless the row says otherwise
- **THEN** it gives findings whose displays are the row's lines, in order:

| Fixture | Members and lock | Lines |
|---|---|---|
| `clean` | `crates/core` as `osq-core`; `crates/kernel/vcs` as `osq-kernel-vcs`, which depends on `osq-core` and `serde_json`; `crates/kernel/storage` as `osq-kernel-storage`, which depends on `osq-kernel-vcs`; `crates/features/run` as `osq-feature-run`, which depends on `osq-kernel-storage` and `osq-core`; `crates/apps/cli` as `osq-cli`, which depends on `osq-feature-run`, `osq-kernel-vcs` and `osq-core` | none |
| `feature-on-feature` | `crates/features/land` as `osq-feature-land`; `crates/features/run` as `osq-feature-run`, which depends on `osq-feature-land` | `osq-feature-run (feature) depends on osq-feature-land (feature)` |
| `upward` | `crates/core` as `osq-core`, which depends on `osq-kernel-vcs`; `crates/kernel/vcs` as `osq-kernel-vcs`, which depends on `osq-feature-run` and `osq-cli`; `crates/features/run` as `osq-feature-run`, which depends on `osq-cli`; `crates/apps/cli` as `osq-cli`; `crates/apps/server` as `osq-server`, which depends on `osq-cli` | `osq-core (core) depends on osq-kernel-vcs (kernel)`, `osq-feature-run (feature) depends on osq-cli (app)`, `osq-kernel-vcs (kernel) depends on osq-cli (app)`, `osq-kernel-vcs (kernel) depends on osq-feature-run (feature)`, `osq-server (app) depends on osq-cli (app)` |
| `no-layer` | `crates/core` as `osq-core`, which depends on `osq-gen`; `tools/gen` as `osq-gen`, which depends on `osq-core` and has no `[lints]` table | `osq-gen: tools/gen is under no layer folder`, `osq-gen: Cargo.toml does not inherit the workspace lints` |
| `no-lock` | a root `Cargo.toml` with the member `crates/core` and no `Cargo.lock` | a `ScanError` naming `Cargo.lock` |

#### Scenario: Inherited lints in a fixture workspace
- **WHEN** `workspace_crate_layers` reads the fixture workspace `tests/fixtures/crate-layers/lints/`, whose members depend on nothing and whose manifests end as the rows say
- **THEN** it gives exactly the lints finding of each row marked with one, sorted by member name:

| Member | Package | Manifest | Finding |
|---|---|---|---|
| `crates/core` | `osq-core` | no `lints` at all | `osq-core: Cargo.toml does not inherit the workspace lints` |
| `crates/kernel/vcs` | `osq-kernel-vcs` | `[lints]` with `workspace = false` | `osq-kernel-vcs: Cargo.toml does not inherit the workspace lints` |
| `crates/kernel/storage` | `osq-kernel-storage` | `[lints.rust]` with `unsafe_code = "allow"`, and no `[lints]` table | `osq-kernel-storage: Cargo.toml does not inherit the workspace lints` |
| `crates/kernel/specs` | `osq-kernel-specs` | `[dependencies]` with `workspace = true`, and no `[lints]` table | `osq-kernel-specs: Cargo.toml does not inherit the workspace lints` |
| `crates/apps/cli` | `osq-cli` | the comment lines `# [lints]` and `# workspace = true` | `osq-cli: Cargo.toml does not inherit the workspace lints` |
| `crates/features/land` | `osq-feature-land` | `[lints]` with `workspace = true # inherit` | none |
| `crates/features/run` | `osq-feature-run` | `lints.workspace=true` above `[package]` | none |

#### Scenario: The workspace keeps its layers and lints
- **WHEN** the corpus test runs `workspace_crate_layers` on this repository
- **THEN** it gives no findings

### Requirement: State names
`state_names(file: &str, source: &str) -> Result<Vec<StateName>, ScanError>`
in `osq-kernel-linter` SHALL give a `StateName { file, line }` for each string
literal of the Rust source `source` that names osq's state, in source order,
with `file` as given and the 1-based line the literal starts on. It reads the
source's tokens at any depth, so literals inside macros count, and leaves
comments, doc comments and attributes out.

A literal names osq's state when one of its words is `.run`, `.jsonl`,
`change.jsonl`, `plan.jsonl`, `planner.jsonl` or `validator.jsonl`, or the name
of a file only osq's state has: `archive-specs.json`, `archive-tried`,
`autopilot-stop.md`, `delivery.lock`, `paused.md`, `plan-run.json` or
`stacked-on`. So code that builds the folder's name from pieces is still found by
the file it reads. A word is a run of ASCII letters, digits, `.`, `_` and `-`. A source that is not Rust
tokens SHALL be a `ScanError::Parse` naming the file.

#### Scenario: State names in source
- **WHEN** `state_names` scans the row's source, written with `\n` escapes, as `a.rs`
- **THEN** the result is the row's lines:

| Source | Lines |
|---|---|
| `fn f() { p.join(".run"); }\n` | 1 |
| `fn f() {\n    p.join(".run/approved");\n}\n` | 2 |
| `fn f() { format!("{archive}/.run/base"); }\n` | 1 |
| ``const A: &str = r"see `.run/events`";\n`` | 1 |
| `fn f() {\n    p.join("change.jsonl");\n    p.join("plan.jsonl");\n}\n` | 2, 3 |
| `fn f() { p.join(format!("{task}.jsonl")); }\n` | 1 |
| `fn f() { g("planner.jsonl", "validator.jsonl"); }\n` | 1, 1 |
| `fn f() { p.join("osq-trees.jsonl"); }\n` | none |
| `fn f() { p.join("task.run"); wake.run(1); }\n` | none |
| ``/// Reads `.run/approved`.\nfn f() {} // .run\n`` | none |
| `#![doc = ".run"]\n#[path = ".run/a.rs"]\nmod a;\n` | none |
| `const A: [&str; 1] = [".run"];\n` | 1 |
| `fn f() { vec![".run"]; }\n` | 1 |
| `fn f() { p.join(format!(".{}", "run")).join("archive-tried"); }\n` | 1 |
| `fn f() {\n    g("archive-specs.json", "autopilot-stop.md");\n    g("delivery.lock", "paused.md");\n    g("plan-run.json", "stacked-on");\n}\n` | 2, 2, 3, 3, 4, 4 |
| `fn f() { g("archive-stopped", "paused"); }\n` | none |

#### Scenario: State names in broken source
- **WHEN** `state_names` scans `fn f() {\n    "open\n` as `a.rs`
- **THEN** it gives a `ScanError::Parse` whose path is `a.rs`

### Requirement: Workspace state names
`workspace_state_names(root: &Path) -> Result<Vec<StateName>, ScanError>`
SHALL scan the runtime code of every member of the Cargo workspace at `root`
as rust-linter "Workspace Node spawns" does, with the same errors, and give
the `StateName`s of each file outside `crates/kernel/storage/src/`, with
`file` relative to `root` written with `/`.

#### Scenario: Fixture workspace state names
- **WHEN** `workspace_state_names` scans `crates/kernel/linter/tests/fixtures/state-names/`, whose member `crates/kernel/storage` names state in `src/lib.rs`, and whose member `crates/other` names it in `src/lib.rs` at lines 4 and 6, in `src/deep/marker.rs` at line 4 and in a file under `tests/`
- **THEN** it gives exactly `crates/other/src/deep/marker.rs` at line 4 and `crates/other/src/lib.rs` at lines 4 and 6, in that order

### Requirement: State name growth
`state_name_growth(names: &[StateName], accepted: &[(&str, usize)]) ->
Vec<StateNameGrowth>` SHALL count the files with a state name per crate, a
crate being the part of the file's path before `/src/`, and give one
`StateNameGrowth { member, files, accepted }` for each crate with more such
files than `accepted` lists for it, 0 for a crate it does not list. The result
is in byte order of the crates, and `files` in byte order of the files. Fewer
files than listed SHALL be no finding. Its display SHALL be
`<member>: <n> files name osq's state and <accepted> may; reach it through
osq-kernel-storage: <files>` on one line, the files joined with `, `.

#### Scenario: Growth per crate
- **WHEN** `state_name_growth` gets names in `crates/a/src/lib.rs`, twice in `crates/b/src/one.rs` and in `crates/b/src/two.rs`, with the row's accepted numbers
- **THEN** it gives the row's findings, where `<a>` is displayed as `crates/a: 1 files name osq's state and 0 may; reach it through osq-kernel-storage: crates/a/src/lib.rs` and `<b>` as `crates/b: 2 files name osq's state and 1 may; reach it through osq-kernel-storage: crates/b/src/one.rs, crates/b/src/two.rs`:

| Accepted | Findings |
|---|---|
| `crates/a` 1, `crates/b` 2 | none |
| `crates/a` 5, `crates/b` 2, `crates/c` 1 | none |
| `crates/a` 1, `crates/b` 1 | `<b>` |
| `crates/b` 1 | `<a>`, `<b>` |

### Requirement: State stays behind storage
No crate of this repository SHALL name osq's state in more files than the
linter kernel's `ACCEPTED_STATE_NAMES` lists for it, so new code reaches osq's
state only through the storage kernel (ADR 034 section 4). That list is the
only place the accepted numbers are kept. A change SHALL only ever lower a
number or remove a crate from it. Only the crates whose
texts tell an agent where its result file goes are listed, and the linter
kernel, which looks for the names.

#### Scenario: Workspace state names never grow
- **WHEN** the corpus test runs `state_name_growth` on this repository's `workspace_state_names` with `ACCEPTED_STATE_NAMES`
- **THEN** it gives nothing, and a failure lists each finding's display on its own line

### Requirement: Server in the crate layers
`workspace_crate_layers` SHALL judge the server, the member at
`crates/apps/server`, as ADR 034 section 1 places it: it may depend on core
and kernel members, and a dependency of it on a feature or an app is a
finding, so logic cannot be called around the server's dispatch. The CLI,
the member at `crates/apps/cli`, may depend on the server. Any other
dependency of an app on an app stays a finding. The lines are those of
"Crate layer gate".

#### Scenario: The server in the crate layers
- **WHEN** `workspace_crate_layers` reads the fixture workspace `tests/fixtures/crate-layers/server/`, where `osq-cli` depends on `osq-feature-run` and `osq-server`, `osq-desk` at `crates/apps/desk` depends on `osq-server`, `osq-server` depends on `axum`, `osq-core`, `osq-kernel-loop` and `osq-feature-run`, and every member inherits the lints
- **THEN** its lines are `osq-desk (app) depends on osq-server (app)` and `osq-server (app) depends on osq-feature-run (feature)`

### Requirement: Server layer names
`server_layer_names(file: &str, source: &str) -> Result<Vec<ForeignName>,
ScanError>` in `osq-kernel-linter` SHALL give each name in a file of the
server that its layer may not use (ADR 034 section 1), in source order. The
layer is the first path part after `crates/apps/server/src/`, its `.rs` left
out:

| Layer | Names it may not use |
|---|---|
| `http`, `mcp` | every identifier that starts with `osq_kernel_` |
| `dispatch` | the identifiers `axum`, `hyper`, `rmcp`, `tokio` and `tower` |

Any other file has none and is not read. Identifiers inside macros count.
Comments, doc comments and strings do not. Source that is not Rust tokens
SHALL be `ScanError::Parse` with the file and the line.

A `ForeignName` SHALL hold the `file`, the 1-based `line` and the `name`, and
display as `<file>:<line> names <name>`.

#### Scenario: Names each server layer refuses
- **WHEN** `server_layer_names` reads, as the row's file, a source with a comment that names `osq_kernel_loop` and `axum`, `use axum::Router;` on line 3, the string `"tokio"` on line 6, and on line 7 a macro call that uses `osq_kernel_loop` and `tokio`
- **THEN** it gives the row's names, each with its line:

| File | Names |
|---|---|
| `crates/apps/server/src/http.rs` | 7 `osq_kernel_loop` |
| `crates/apps/server/src/http/a.rs` | 7 `osq_kernel_loop` |
| `crates/apps/server/src/mcp/a.rs` | 7 `osq_kernel_loop` |
| `crates/apps/server/src/dispatch.rs` | 3 `axum`, 7 `tokio` |
| `crates/apps/server/src/dispatch/a.rs` | 3 `axum`, 7 `tokio` |
| `crates/apps/server/src/serve.rs` | none |
| `crates/apps/server/src/https.rs` | none |
| `crates/apps/server/tests/http.rs` | none |
| `crates/apps/cli/src/http.rs` | none |

#### Scenario: Broken server source
- **WHEN** `server_layer_names` reads `fn a() {}`, a newline and `)` as `crates/apps/server/src/http.rs`, and `)` as `crates/core/src/lib.rs`
- **THEN** the first is a `ScanError::Parse` that names the file and line 2, and the second gives none

### Requirement: Workspace server layers
`workspace_server_layers(root: &Path) -> Result<Vec<ForeignName>, ScanError>`
SHALL give what `server_layer_names` finds in every Rust file under a
member's `src/`, in the order and with the errors of "Workspace append
calls". Corpus tests SHALL run it on this repository and fail listing each
name, and fail when a member other than `osq-server` depends directly on
`axum`, `hyper`, `rmcp`, `tokio` or `tower`, as "Direct dependents" finds.

#### Scenario: A workspace with a server
- **WHEN** `workspace_server_layers` reads a scratch workspace with `crates/core` and `crates/apps/server`, whose `crates/core/src/lib.rs`, `crates/apps/server/src/lib.rs` and `crates/apps/server/src/dispatch.rs` each hold `use axum::Router;` and whose `crates/apps/server/src/http/a.rs` holds `use osq_kernel_vcs::Git;`
- **THEN** its lines are `crates/apps/server/src/dispatch.rs:1 names axum` and `crates/apps/server/src/http/a.rs:1 names osq_kernel_vcs`

#### Scenario: The server keeps its layers
- **WHEN** the corpus test runs `workspace_server_layers` on this repository
- **THEN** it gives no names

#### Scenario: Only the server depends on a transport
- **WHEN** the corpus test runs `workspace_direct_dependents` on this repository for `axum`, `hyper`, `rmcp`, `tokio` and `tower`
- **THEN** no member but `osq-server` is given

### Requirement: Remembered code tags
`build_link_graph` SHALL keep the "Code tags" of each Rust source in a
`FileMemo` of rust-specs "Remembered files", a source that does not parse
included, so a process that builds the graph again parses only the sources that
changed. The graph and its errors SHALL stay as "Link graph build" says.

#### Scenario: A source changed between builds
- **WHEN** a test builds the graph of a project whose one function implements `a/one` twice, then changes the tag to `a/two` and builds, then makes the source one that does not parse and builds
- **THEN** the `implements` edges end at `a/one`, `a/one` and `a/two`, and the last build gives `ScanError::Parse`

### Requirement: Member uses
`workspace_member_uses(root: &Path) -> Result<Vec<MemberUses>, ScanError>` in
`osq-kernel-linter` SHALL give every member of the workspace at `root` in
manifest order, each with its folder as `member` and, as `uses`, the folders of
the members whose package its `[[package]]` entry in the root's `Cargo.lock`
lists in its `dependencies`, in manifest order. A crate that only tests need
counts too, because the lock does not tell them apart; a package that is no
member does not. It reads the members and the lock as "Direct dependents" does,
with the same `ScanError`.

#### Scenario: Members and what they use
- **WHEN** the workspace has the members `z`, `a` and `deep/b`, named `top`, `middle` and `low`, first without a `Cargo.lock`, and then with one in which `top` uses `low`, `middle` and `serde`, `middle` uses `low`, and `low` uses `serde`
- **THEN** the first gives a `ScanError` that names `Cargo.lock`
- **AND** the second gives `z` with `a` and `deep/b`, `a` with `deep/b`, and `deep/b` with nothing

### Requirement: Part uses
`part_uses(root: &Path) -> Result<BTreeMap<String, BTreeSet<String>>, ScanError>`
in `osq-kernel-linter` SHALL give every capability that owns the `Cargo.toml` of
a member of the workspace at `root`, with the names of the other capabilities
whose members its own members use, as "Member uses" gives them. A member that no
capability owns gives no part and is in no uses. A root without a `Cargo.toml`
SHALL give none, because uses are read from Rust workspaces only.

#### Scenario: Parts and what they use
- **GIVEN** the crate `shop` of `selling`, the crates `price/a` and `price/b` of `pricing`, the crate `lost` of nobody, and `web`, which owns no crate
- **WHEN** `part_uses` reads the folder before it has a `Cargo.toml`, before it has a `Cargo.lock`, and when `shop` uses all the others, `price/a` uses `price/b` and `lost` uses `shop`
- **THEN** the first gives no parts, the second a `ScanError` that names `Cargo.lock`, and the third `pricing`, which uses nothing, and `selling`, which uses `pricing`
