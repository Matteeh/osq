## ADDED Requirements

### Requirement: Doctor tests ignore strays
Every test of the doctor feature except those in `tests/doctor_strays.rs`
SHALL read doctor's text, and the message of a `Failed` doctor, through
`without_strays(text)` in the crate's `tests/support/mod.rs`, so a process
anywhere on the machine that "Doctor stray processes" reports never changes
their outcome. `without_strays` removes the text's last line, with the line
break before it, when that line starts with `[warn] stray-processes: `, and
keeps a final line break the text ends with; any other text is returned as
it is. `tests/doctor_strays.rs` keeps reading doctor's text whole.

#### Scenario: Stray line removed
- **WHEN** `without_strays` reads the row's text, written with `\n` escapes
- **THEN** it returns the row's result:

| Text | Result |
|---|---|
| `[ok] a\n[warn] stray-processes: 1 stray process: x\n` | `[ok] a\n` |
| `[fail] b\n[warn] stray-processes: 1 stray process: x` | `[fail] b` |
| `[ok] a\n` | `[ok] a\n` |
| `[warn] stray-processes: x\n[ok] a\n` | `[warn] stray-processes: x\n[ok] a\n` |
| `[warn] stray-processes: x\n` | the empty text |
