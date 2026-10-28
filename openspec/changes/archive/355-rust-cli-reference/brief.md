---
queue_item: rust-cli-reference
queue_hash: sha256:5b6f5e9e75c7d943507d06774f44c212dd552c72522253e80e6f4a96c4cffc92
planner: null
date: 2026-10-26
---

### Goal

The CLI reference page on the docs site lists exactly the commands, arguments and options the Rust CLI parses, so the site never claims a command or flag that `osq` does not have, and never misses one it has.

### Context

As of 2026-10-25:

- `docs/scripts/cli-reference.mjs` writes `docs/src/content/docs/docs/reference/cli.md` before every `astro dev` and `astro build`. It loads `createProgram` from `src/cli` with jiti, and reads the groups from `src/cli/help-groups.ts` and `src/cli/slices.ts`. Without the root's dependencies it keeps the committed page.
- Each Rust feature lists its commands as data through `Feature::commands()`, a `Command` with `name`, `summary` and `usage`. `run_cli` builds the top help and each command's help from that list (rust-cli "CLI help"). The list has no options with descriptions and no groups, which the TypeScript reference prints.
- rustdoc (`cargo doc`) documents the Rust crates for people working on osq. It stays local and is not part of the docs site.

### Requirements

- The Rust CLI prints its whole command list as one JSON document, each command with its name, summary, usage, arguments, and options with their descriptions, plus the group each command belongs to. The text help and the JSON both come from the same `Command` data, so neither can drift from what dispatch accepts.
- `Command` gains what the reference needs, such as options and a group, added through its constructors so features that set none still build (ADR 028).
- Once the Rust binary is the `osq` on the path, `cli-reference.mjs` builds the page from that JSON, and keeps the committed page with a warning when the binary is missing, as it does today without dependencies.
- A Rust test proves that every command a feature dispatches appears in the JSON with its options, and that every option in the JSON is one its command accepts.

### Non-goals

- Hosting rustdoc output on the docs site.
- Changing the docs site's layout or other pages.
- The TypeScript CLI's reference, which the script keeps building until the switch.
