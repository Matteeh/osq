## MODIFIED Requirements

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
