## ADDED Requirements

### Requirement: Stack circle rule
Core SHALL find the stacked approvals that wait for each other, as a pure
function of their `.run/stacked-on` lines. `stack_circles` takes each stacked
folder with its lines, as "Stack cut rule" parses them, and gives the circles
sorted by their first folder.

A folder leads to another when one of its lines names it, or a folder it leads
to does. Only stacked folders count: a line that names any other folder leads
nowhere. A folder is in a circle when it leads back to itself, and two folders
are in the same circle when each leads to the other.

A `StackCircle` holds:

- `folders`: its folders, sorted.
- `reject`: the folder to reject. It is the first of its folders that no
  declared line of any stacked folder names, since rejecting that one stops no
  other change. Without such a folder it is the first folder.
- `starts`: the circle's folders with a line that names `reject`, sorted, when
  no declared line names `reject`, and otherwise none.

Its `command()` is `osq reject <id> --reason "waits in a circle"` for
`reject`. Its `detail()` is `<ids> wait for each other; after this command,
wait for <starts> to start, then approve <id> again`, or, with no `starts`,
`<ids> wait for each other; after this command, change what <id> waits for,
then approve it again`. An id is the folder's leading digits, or its whole name
without any, `<ids>` and `<starts>` are joined by `, `, and `<id>` is that of
`reject`.

#### Scenario: Circles of stacked approvals
- **WHEN** `stack_circles` reads the row's stacked folders, each written as its folder, a colon and its lines separated by `;`
- **THEN** it gives the row's circles, each written as its folders, then `reject`, then `starts`:

| Stacked folders | Circles |
|---|---|
| `404-a: 407-d x overlap c`, `405-b: 404-a x`, `406-c: 405-b x`, `407-d: 406-c x` | `404-a 405-b 406-c 407-d`, reject `407-d`, starts `404-a` |
| `001-a: 002-b x`, `002-b:` with no lines | none |
| `001-a: 009-z x overlap c` | none |
| `001-a: 002-b x`, `002-b: 001-a x` | `001-a 002-b`, reject `001-a`, starts none |
| `001-a: 002-b x overlap c`, `002-b: 001-a x overlap c` | `001-a 002-b`, reject `001-a`, starts `002-b` |
| `001-a: 002-b x overlap c`, `002-b: 001-a x overlap c`, `003-c: 001-a x` | `001-a 002-b`, reject `002-b`, starts `001-a` |
| `001-a: 003-c x overlap c`, `002-b: 003-c x overlap c`, `003-c: 001-a x; 002-b x` | `001-a 002-b 003-c`, reject `003-c`, starts `001-a 002-b` |
| `001-a: 002-b x`, `002-b: 001-a x`, `003-c: 004-d x overlap c`, `004-d: 003-c x` | `001-a 002-b`, reject `001-a`, starts none; then `003-c 004-d`, reject `004-d`, starts `003-c` |

#### Scenario: Circle texts
- **WHEN** the texts of the first and the only circle of the first and fourth rows of "Circles of stacked approvals", and of a circle of `alpha` and `beta` whose lines name each other as overlaps, are read
- **THEN** they are:

| Circle | `command()` | `detail()` |
|---|---|---|
| first row | `osq reject 407 --reason "waits in a circle"` | `404, 405, 406, 407 wait for each other; after this command, wait for 404 to start, then approve 407 again` |
| fourth row | `osq reject 001 --reason "waits in a circle"` | `001, 002 wait for each other; after this command, change what 001 waits for, then approve it again` |
| `alpha` and `beta` | `osq reject alpha --reason "waits in a circle"` | `alpha, beta wait for each other; after this command, wait for beta to start, then approve alpha again` |
