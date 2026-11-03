---
queue_item: rust-config-parse-split
queue_hash: sha256:0b38a41956836c9f9831675f110dd4741da6f336a3ac05b89eaeb817e0126214
planner: null
date: 2026-11-03
---

### Goal

`parse_config` reads all seventeen top-level keys in one function, and it is at 79 of clippy's 80 lines. The next table, such as the loop's poll or the watch service settings, cannot be added without bending the design around the limit. Split it now so config shape is decided on its merits.

### Context

As of 2026-10-27:

- `crates/kernel/config/src/config.rs` `parse_config` is a run of `match blocks::value::table(...)` arms, one per table, then one `Config { .. }` literal; 79 body lines against `too-many-lines-threshold = 80` in `clippy.toml`.
- 363 already bent around it: its executor made `read_land` take the raw value instead of a `Table` "to keep `parse_config` within the 80-line clippy limit".
- 366 (change lock holder) put its keys in `[timeouts]` on their merits, not for space.

### Requirements

- `parse_config` reads the tables in a few named steps, such as roles, harnesses and checks, each well under the limit, so a new table adds about one line to one step.
- Reading order and every error stay as rust-config "Config file" says: the top-level unknown-key check first, then each key in the listed order, first problem returned.
- Behaviour is unchanged: every existing config test passes as it is.

### Non-goals

- New config keys or tables.
- Changing how a single table is read.
