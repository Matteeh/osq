## MODIFIED Requirements

### Requirement: Inbox trees
With `vcs.enabled` and a git repository at the root, the inbox SHALL read
every tree's changes, as `list_tree_changes` gives them from `change_trees`
over git's worktrees and the stacked folders, and refuse a git error with
`FeatureError::failed("inbox", <its text>)`. Otherwise it reads the root
alone with `list_changes`. The Landed group reads only the root tree's
changes; every other group reads them all.

It reads in full, with `read_change`, only the changes that are not archived
and the archived changes an item names. Of every other archived change it
reads only what `read_archived_events` gives, so a damaged archived change
that no item names never fails the inbox. A change it reads in full that
cannot be read fails it as before.

#### Scenario: Worktree changes with vcs on and off
- **WHEN** `InboxFeature::new()` runs `inbox` on the scratch repository of "Archived worktree changes", first with `osq.toml` holding `[vcs]`, `enabled = true`, `author = "osq <osq@example.com>"` and a `worktreeRoot` naming an empty scratch folder, then with no `osq.toml`
- **THEN** with vcs on, its Needs you group holds the five lines that scenario lists and its Landed since last look group is `  (none)`; with vcs off, its Needs you group is the one line `  001: Draft change — osq approve 001`, and both other groups are `  (none)`

### Requirement: Landed items
The Landed since last look group SHALL hold, as TypeScript's
`collectLandedItems` does, one item for each archived change that
`read_archived_events` gives an archive time. With a last-look cursor, as "Last-look cursor" reads
it, the group holds every such change archived strictly after the cursor;
without one, at most the first ten. Either way the items are sorted by
archive time, newest first, then by id. Its title is its snapshot title,
or its folder name when that is empty. Its line is
`  <id>: <title> — archived <archive time><disclosed> — osq show <id>`,
where `<disclosed>` is empty unless at least one of its disclosures holds a
deviation, missing context or an outside-scope section, and then is
` — disclosed: ` followed by, joined by `, ` and in this order, each of
`deviated <count>`, `missing context <count>` and `outside scope <count>`
whose count of tasks holding that section is above 0.

#### Scenario: Newest ten landed changes
- **WHEN** `InboxFeature::new()` runs `inbox` on a scratch project with twelve archived changes `101-a` to `112-l`, each with a `proposal.md` titled with its folder's letter in upper case, such as `A`, and a `change.jsonl` whose one event is `archived` at `2026-10-<day>T10:00:00.000Z`, where the day is the folder number minus 100 written with two digits, except that `112-l` has no archived event and `111-k` is archived at the same time as `110-j`
- **THEN** its Landed since last look group is exactly these lines:

| Line |
|---|
| `  110: J — archived 2026-10-10T10:00:00.000Z — osq show 110` |
| `  111: K — archived 2026-10-10T10:00:00.000Z — osq show 111` |
| `  109: I — archived 2026-10-09T10:00:00.000Z — osq show 109` |
| `  108: H — archived 2026-10-08T10:00:00.000Z — osq show 108` |
| `  107: G — archived 2026-10-07T10:00:00.000Z — osq show 107` |
| `  106: F — archived 2026-10-06T10:00:00.000Z — osq show 106` |
| `  105: E — archived 2026-10-05T10:00:00.000Z — osq show 105` |
| `  104: D — archived 2026-10-04T10:00:00.000Z — osq show 104` |
| `  103: C — archived 2026-10-03T10:00:00.000Z — osq show 103` |
| `  102: B — archived 2026-10-02T10:00:00.000Z — osq show 102` |

#### Scenario: Landed after the cursor
- **WHEN** `InboxFeature::new()` with an empty scratch home runs `inbox` on the scratch project of "Newest ten landed changes", once for each row's cursor file content
- **THEN** its Landed since last look group holds the row's lines, from the table of "Newest ten landed changes" with `  101: A — archived 2026-10-01T10:00:00.000Z — osq show 101` after its last line:

| Cursor file | Lines |
|---|---|
| `{"lastLook":"2026-10-08T10:00:00.000Z"}` | the `110`, `111` and `109` lines |
| `{"lastLook":"2026-09-01T00:00:00.000Z"}` | all eleven lines |
| `{"lastLook":"2026-10-11T00:00:00.000Z"}` | none, so the group is `  (none)` |
| `{"lastLook":"later"}` | the first ten lines |
| `not json` | the first ten lines |
