## ADDED Requirements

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
