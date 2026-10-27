## ADDED Requirements

### Requirement: Bounded test children
The test suite SHALL fail when a file under `tests/`, at any depth, whose
name ends in `.ts`, `.tsx`, `.js`, `.mjs`, `.cjs` or `.sh`, holds a line
with a child command that never ends on its own. `findUnboundedChildren(file,
text)` in `tests/bounded-children-check.ts` finds them with the forms and
order of rust-linter "Unbounded test children": `while :`, `while true`,
`sleep infinity`, `tail -f`, and `setInterval(() => {})` for a line that,
with every whitespace character removed, contains `setInterval(()=>{}`. It
returns `{ file, line, form }` objects. `tests/bounded-children.test.ts`
runs it over `tests/` and fails naming each `tests/<path>:<line>: <form>`.
A test that needs a child to outlive a signal uses one that still ends
within seconds, such as `setTimeout(() => {}, 10_000)` or `sleep 2`. The
check's own test files build each form from two string pieces so they hold
none of the forms.

#### Scenario: Child command forms in TypeScript
- **WHEN** `findUnboundedChildren` reads the row's text, written with `\n` escapes, as `tests/t.ts`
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
| `setTimeout(() => {}, 10000);` | none |
| `setInterval(tick, 1000);` | none |
| `enabled: 'yes'` | none |

#### Scenario: Test children end in TypeScript
- **WHEN** `tests/bounded-children.test.ts` scans `tests/`
- **THEN** it finds no unbounded child
