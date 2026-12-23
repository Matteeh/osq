## ADDED Requirements

### Requirement: Languages
`Language` in `osq-core`, exported from the crate root, SHALL be the
languages osq knows, as TypeScript's `LANGUAGE_PRESETS` in
`src/kernel/languages/presets.ts` lists them, in that order: `TypeScript`,
`Rust`, `Python` and `Go`. It derives `Debug`, `Clone`, `Copy`,
`PartialEq`, `Eq`, `PartialOrd`, `Ord` and `Hash`, and `Language::ALL`
holds the four in that order. Its pure methods give each preset's data:

| Language | `id()` | `name()` | `manifests()` | `lock_files()` | `extensions()` |
|---|---|---|---|---|---|
| `TypeScript` | `typescript` | `TypeScript/JavaScript` | `package.json` | `package-lock.json`, `pnpm-lock.yaml`, `yarn.lock` | `.ts`, `.tsx`, `.mts`, `.cts`, `.js`, `.jsx`, `.mjs`, `.cjs` |
| `Rust` | `rust` | `Rust` | `Cargo.toml` | `Cargo.lock` | `.rs` |
| `Python` | `python` | `Python` | `pyproject.toml` | `poetry.lock`, `uv.lock` | `.py` |
| `Go` | `go` | `Go` | `go.mod` | `go.sum` | `.go` |

This is the first piece of a Rust languages adapter (ADR 017): code that
needs a path's language asks it here.

#### Scenario: Language presets
- **WHEN** a test reads `Language::ALL` and each language's methods
- **THEN** they are the table's, in its order

### Requirement: Language of a path
`language_of(path: &str, manifests: &[String]) -> Option<Language>` in
`osq-core`, exported from the crate root, SHALL give a path's language as
TypeScript's `languageOf` in `src/kernel/languages/language-map.ts` does.
`path` is a project-relative POSIX path, and `manifests` the
project-relative POSIX paths of the manifest files that exist, as the
caller found them; it reads no file. A manifest marks its folder as a
package of the language whose `manifests()` holds its file name. It SHALL
find the nearest folder at or above `path`'s folder that holds a package,
and give the language of a package there that claims `path`: one whose
`extensions()` holds `path`'s extension, or whose `manifests()` or
`lock_files()` hold its file name. With no such folder, or no package
there that claims `path`, it SHALL give `None`, without looking further
up.

#### Scenario: Paths and their languages
- **WHEN** `language_of` reads the row's path with the manifests `package.json` and `crates/core/Cargo.toml`
- **THEN** it gives the row's language:

| Path | Language |
|---|---|
| `src/index.ts` | `TypeScript` |
| `pnpm-lock.yaml` | `TypeScript` |
| `package.json` | `TypeScript` |
| `crates/core/src/lib.rs` | `Rust` |
| `crates/core/Cargo.lock` | `Rust` |
| `crates/core/Cargo.toml` | `Rust` |
| `crates/core/notes.md` | none |
| `crates/core/build.ts` | none |
| `crates/core/tests/fixtures/golden.ts` | none |
| `tools/x.rs` | none |
| `top.txt` | none |

#### Scenario: No manifest
- **WHEN** `language_of` reads `src/main.rs`, and then `notes.txt`, with no manifests
- **THEN** it gives none for each

#### Scenario: Two packages in one folder
- **WHEN** `language_of` reads the row's path with the manifests `tools/package.json` and `tools/Cargo.toml`
- **THEN** it gives the row's language:

| Path | Language |
|---|---|
| `tools/a.ts` | `TypeScript` |
| `tools/src/b.rs` | `Rust` |
| `tools/c.py` | none |
