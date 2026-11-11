## ADDED Requirements

### Requirement: Manifest dependency names
The run feature SHALL read the dependency names a manifest's text declares,
by the manifest's file name, as TypeScript's `readManifestPackageNames` in
`src/watcher/dependencies.ts` and `cargoManifestDependencies` in
`src/kernel/languages/cargo-manifest.ts` do. A file with another name is
not a manifest.

- `package.json`: the sorted, distinct keys of the objects under
  `dependencies`, `devDependencies`, `peerDependencies` and
  `optionalDependencies` of the top-level JSON object. Text that is not a
  JSON object, and a section that is not an object, give no names and no
  error.
- `Cargo.toml`: the text is parsed with the workspace's `toml` crate. A
  dependency table is the table at the key path `dependencies`,
  `dev-dependencies`, `build-dependencies`, `dev_dependencies` or
  `build_dependencies`, either at the top, under `workspace` for
  `dependencies` only, or under `target.<platform>`. Each key of a
  dependency table declares a crate, named by the string under `package`
  in the key's table when it has one, and by the key otherwise. The names
  are sorted and distinct. Text the parser refuses gives the error
  `line <n>: cannot read this TOML`, where `<n>` is the 1-based line of the
  first byte of the parser error's span, or 1 when it has none.

#### Scenario: Crates a Cargo manifest declares
- **WHEN** a test reads the row's `Cargo.toml` text, written with `\n` for each line break
- **THEN** it gives the row's names, or the row's error:

| Manifest | Result |
|---|---|
| `[package]\nname = "app"\nversion = "0.1.0"\n\n[dependencies]\nserde = "1.0"\n` | `serde` |
| `[dependencies]\nserde = { version = "1", features = ["derive"] }\n\n[dev-dependencies]\ninsta = "1"\n\n[build-dependencies]\ncc = "1"\n` | `cc`, `insta`, `serde` |
| `[target.'cfg(unix)'.dependencies]\nlibc = "0.2"\n[target.x86_64-pc-windows-msvc.dev-dependencies]\nwinapi = "0.3"\n` | `libc`, `winapi` |
| `[workspace]\nmembers = [\n  "crates/core", # core\n  "crates/cli",\n]\n\n[workspace.dependencies]\nanyhow = "1"\n` | `anyhow` |
| `[workspace.dev-dependencies]\nanyhow = "1"\n` | none |
| `[dependencies.tokio]\nversion = "1"\nfeatures = ["full"]\n` | `tokio` |
| `[dependencies]\njson = { package = "serde_json", version = "1" }\n` | `serde_json` |
| `[dependencies.yaml]\npackage = "serde_yaml"\nversion = "0.9"\n` | `serde_yaml` |
| `[dependencies]\nanyhow.workspace = true\n"quoted-name" = "1"\n` | `anyhow`, `quoted-name` |
| `[dependencies]\nserde = "1"\n[dev-dependencies]\nserde = "1"\n` | `serde` |
| `[package]\ndescription = """\n[dependencies]\nfake = "1"\n"""\n[dependencies]\nreal = "1" # comment\n` | `real` |
| `[package]\nname = "app"\n[features]\ndefault = ["serde"]\n` | none |
| `[dependencies]\nserde = "1.0\n` | `line 2: cannot read this TOML` |
| `[dependencies]\nserde = { version = "1"\n` | `line 2: cannot read this TOML` |
| `[dependencies\nserde = "1"\n` | `line 1: cannot read this TOML` |
| `[dependencies]\nserde "1"\n` | `line 2: cannot read this TOML` |
| `[dependencies]\nserde = "1" extra\n` | `line 2: cannot read this TOML` |

#### Scenario: Packages a package manifest declares
- **WHEN** a test reads the row's `package.json` text
- **THEN** it gives the row's names and no error:

| Manifest | Names |
|---|---|
| `{"dependencies":{"yaml":"1","chokidar":"4"},"devDependencies":{"tsx":"4"}}` | `chokidar`, `tsx`, `yaml` |
| `{"peerDependencies":{"a":"1"},"optionalDependencies":{"b":"1"},"dependencies":{"a":"2"}}` | `a`, `b` |
| `{"name":"app","scripts":{"vue":"x"}}` | none |
| `{"dependencies":["vue"]}` | none |
| `not json` | none |
| `[1]` | none |

### Requirement: Dependency gate
After "Run scope audit" passes and before "Run verdict", `run` SHALL record
the dependencies the task added and kill the task when an accepted ADR
denies one, as TypeScript's `checkDependencies` in
`src/watcher/dependencies.ts` does. With `<tree>` the root the task ran
in, it SHALL:

1. take the manifests: each file rust-loop `scope_files` gives for `<tree>`
   and the task's `scope` whose file name is `package.json` or
   `Cargo.toml`, as `/`-separated paths relative to `<tree>`, in byte
   order;
2. for each manifest, take as its earlier names the names "Manifest
   dependency names" gives for the text rust-vcs `show` gives for `HEAD`
   and the path, through a `GitVcs` at `<tree>` with the config's
   `timeouts`, and no names when `HEAD` has no such file or its text gives
   an error; then read the file's text now, passing over a manifest that
   is not a file now. An error now lists the manifest as unreadable with
   that error; otherwise each name now that is not an earlier name is an
   added pair of the file and the name;
3. go on to the verdict when no pair is added and no manifest is
   unreadable;
4. when a pair is added, append to `.run/events/<task>.jsonl` one
   `dependencies_added` event line, with the time now, whose `added` is
   the pairs as `{"file":"<path>","name":"<name>"}` objects in byte order
   of the file, then of the name;
5. read the decisions with rust-specs `read_decisions` at `<tree>` with
   the folders `decisions` and `openspec`. For each added pair in order,
   and each ADR in the order read whose `status` is `accepted` and whose
   `denies` holds the name, take the line
   `- <name> in <file>: ADR <number>: <rule>`. With any such line, kill the
   task as `denied_dependency`, as "Dead record" says, with the marker
   `---\nreason: denied_dependency\n---\nThe task added packages an accepted ADR denies:\n`
   followed by each line and a `\n`;
6. otherwise, when a manifest is unreadable and any accepted ADR has a
   name in `denies`, kill the task as `denied_dependency` with the marker
   `---\nreason: denied_dependency\n---\nosq cannot read the dependency tables of these manifests:\n`
   followed by `- <file>: <error>` and a `\n` for each unreadable
   manifest, in order;
7. otherwise go on to the verdict.

The earlier names come from `HEAD` because a task starts from its tree's
last commit: in an osq worktree every verified task is committed and a
dead task's edits are discarded, so `HEAD` holds the manifest as the task
found it, and an adopting run reads the same baseline. A removed name and
a name moved between sections are not added. A `VcsError` SHALL fail the
run as a `Failed` error with its display. No package name and no manifest
name SHALL come from config: the deny list is the accepted ADRs' `denies`.

#### Scenario: Dependency outcomes
- **WHEN** `run` runs with the arguments `1`, `1` on a git repository built as "Run outcomes" builds its repository, where before the first commit the project also holds `src/package.json` with `{"dependencies":{"left":"1"}}`, `src/Cargo.toml` with `[dependencies]\nserde = "1"\n`, and `decisions/009-no-vue.md`, an ADR whose `status` is the row's, whose `rule` is `No Vue.` and whose `denies` are `vue` and `tokio`, with a committed fake pi that writes the row's file and then does what the `done` mode of "Run outcomes" does
- **THEN** the task ends as the row says, the `dependencies_added` lines of `.run/events/1.jsonl` are the row's, each before any `dead` line, and a dead task's `.run/dead/1.md` is `---\nreason: denied_dependency\n---\n` followed by the row's body:

| ADR status | The fake pi writes | Result | `added` | Marker body |
|---|---|---|---|---|
| `accepted` | nothing more | done | no event | |
| `accepted` | `src/package.json` with `{"dependencies":{"left":"1","chokidar":"4"}}` | done | `src/package.json` `chokidar` | |
| `accepted` | `src/package.json` with `{"dependencies":{"left":"1"},"devDependencies":{"vue":"3","axios":"1"}}` | `denied_dependency` | `src/package.json` `axios`, `src/package.json` `vue` | `The task added packages an accepted ADR denies:\n- vue in src/package.json: ADR 009: No Vue.\n` |
| `accepted` | `src/Cargo.toml` with `[dependencies]\nserde = "1"\ntokio = "1"\n` | `denied_dependency` | `src/Cargo.toml` `tokio` | `The task added packages an accepted ADR denies:\n- tokio in src/Cargo.toml: ADR 009: No Vue.\n` |
| `accepted` | `src/Cargo.toml` with `[dependencies]\nserde = "1"\nrt = { package = "tokio", version = "1" }\n` | `denied_dependency` | `src/Cargo.toml` `tokio` | `The task added packages an accepted ADR denies:\n- tokio in src/Cargo.toml: ADR 009: No Vue.\n` |
| `accepted` | `src/Cargo.toml` with `[dependencies]\ntokio = "1"\n` and `src/package.json` with `{"dependencies":{"vue":"3"}}` | `denied_dependency` | `src/Cargo.toml` `tokio`, `src/package.json` `vue` | `The task added packages an accepted ADR denies:\n- tokio in src/Cargo.toml: ADR 009: No Vue.\n- vue in src/package.json: ADR 009: No Vue.\n` |
| `superseded` | `src/package.json` with `{"dependencies":{"left":"1","vue":"3"}}` | done | `src/package.json` `vue` | |
| `accepted` | `src/package.json` with `{"dependencies":{}}` | done | no event | |
| `accepted` | `src/package.json` with `{"devDependencies":{"left":"1"}}` | done | no event | |
| `accepted` | `src/package.json` with `not json` | done | no event | |
| `accepted` | `src/Cargo.toml` with `[dependencies\n` | `denied_dependency` | no event | `osq cannot read the dependency tables of these manifests:\n- src/Cargo.toml: line 1: cannot read this TOML\n` |
| `superseded` | `src/Cargo.toml` with `[dependencies\n` | done | no event | |

#### Scenario: New manifest counts every name
- **WHEN** `run` runs on the repository of "Dependency outcomes" with the `accepted` ADR, where the first commit holds no `src/Cargo.toml` and the fake pi writes `src/Cargo.toml` with `[dependencies]\nserde = "1"\n`
- **THEN** the task is done, and `.run/events/1.jsonl` holds one `dependencies_added` line whose `added` is the one pair of `src/Cargo.toml` and `serde`
