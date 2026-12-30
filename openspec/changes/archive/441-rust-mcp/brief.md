---
queue_item: rust-mcp
queue_hash: sha256:bb17fcc9a1890c609b2c813ecf802082329892bade9886ad2a75f74e8844a20d
planner: null
date: 2026-12-30
---

### Goal

An AI client can read a project and write a plan through `osq mcp`, with its tools built from the same definitions as the HTTP routes.

### Context

ADR 034 section 6. The nine tools of ADR 015 are `plan`, `list_files`, `read_file`, `write_file`, `edit_file`, `delete_file`, `spec`, `query` and `lint`. TypeScript answers the protocol by hand in `src/cli/mcp*.ts`.

### Requirements

- `osq mcp` serves over stdio with `rmcp`, used only in the server crate's `mcp/`, and answers both the current protocol version and the earlier handshake.
- The tool list and each input schema come from the operations and commands marked for MCP. The nine tools keep their names and their text.
- A test over the whole registry proves that no `Human` or `Local` command or operation can be reached, even by name.
- File tools write only inside one unapproved change folder.
- With a server configured, `osq mcp` forwards to it, as today.

### Non-goals

- MCP over HTTP. It gets its own item after this one, and needs sign-in before it is public.
- New tools.
