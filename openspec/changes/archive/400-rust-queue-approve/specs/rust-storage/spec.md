## ADDED Requirements

### Requirement: Queue approval record
`osq-kernel-storage` SHALL read and write `<project_root>/openspec/.run/queue-approval.md`
as TypeScript's `readQueueApproval` and `writeQueueApproval` do. These
items SHALL be public and exported from the crate root:

- `QueueApproval`, deriving `Debug`, `Clone`, `PartialEq` and `Eq`, holding `approved_at: String`, `approver: String`, `items: Vec<QueueApprovalEntry>` and `hash: String`.
- `QueueApprovalEntry`, deriving the same traits, holding `slug: String` and `hash: String`.
- `ItemApproval`, an enum deriving `Debug`, `Clone`, `Copy`, `PartialEq` and `Eq`, with the variants `Approved`, `Changed` and `Unapproved`.

`write_queue_approval(project_root: &Path, items: &[QueueApprovalEntry],
approver: &str, approved_at: &str) -> io::Result<QueueApproval>` SHALL
create `openspec/.run/` when needed and write the file through
`write_durable`, with the bytes TypeScript's `writeQueueApproval` writes for
the same arguments: `---\n`, the keys `approved_at`, `approver` and `items`
as the `yaml` package's `stringify` writes them, then `---\n`. `items` is
`items: {}` when there is none, and otherwise `items:` followed by one
`  <slug>: <hash>` line per entry. The entries keep their given order,
except that a slug that is a canonical decimal integer below 4294967295,
with no leading zero unless it is `0`, comes first, in ascending numeric
order, as JavaScript orders an object's keys. A slug is written in double
quotes when YAML's core schema would read it as something other than a
string: `true`, `false`, `null`, digits only, `0x` and hex digits, `0o` and
octal digits, and digits, `e`, an optional `-` and digits. Every other slug
is written plain. The approver is written as `""` when empty and otherwise
as the `yaml` package writes a string, which the fixtures fix. It SHALL
return the record it wrote, whose `hash` is `sha256:` followed by the 64
lowercase hexadecimal digits of the SHA-256 of the bytes written, and whose
`items` are the given entries in the given order.

`read_queue_approval(project_root: &Path) -> Option<QueueApproval>` SHALL
return `None` when the file is missing or cannot be read, when its
frontmatter does not parse, when `approved_at` or `approver` is not a
string, when `items` is not a mapping, or when a value in `items` is not a
string. A key in `items` is read as its text, whether written as a string
or as an integer. `hash` is the SHA-256 of the file's text, written as
above, and `items` are in the file's order.

`item_approval(approval: Option<&QueueApproval>, slug: &str, hash: &str)
-> ItemApproval` SHALL return `Unapproved` without a record or when the
record names no entry with that slug, `Approved` when the entry's hash
equals `hash`, and `Changed` otherwise.

#### Scenario: Queue approval records match TypeScript
- **WHEN** `write_queue_approval` writes each row's arguments in a scratch project, and `read_queue_approval` then reads the file back
- **THEN** the file is byte for byte the fixture TypeScript's `writeQueueApproval` printed for that row, the returned record and the read record both have the fixture's `sha256:` hash, and the read record holds the row's approver, time and every entry with its hash:

| Approver | Approved at | Entries |
|---|---|---|
| `Ann Example <ann@example.com>` | `2026-11-22T10:00:00.000Z` | `alpha` `sha256:aa`, `2-b` `sha256:bb`, `123` `sha256:cc` |
| empty | `2026-11-22T10:00:00.000Z` | none |
| `Ann: "Q" <a@b>` | `2026-11-22T10:00:00.000Z` | `true` `sha256:dd`, `null` `sha256:ee` |
| `x #y` | `2026-11-22T10:00:00.000Z` | `zz` `h`, `10` `h`, `2` `h`, `01` `h`, `4294967295` `h`, `1e3` `h`, `1e-3` `h`, `0x1f` `h`, `0o7` `h`, `0b1` `h`, `false` `h`, `nan` `h`, `yes` `h`, `1-2` `h` |

#### Scenario: Queue approval records that do not read
- **WHEN** `read_queue_approval` reads a scratch project whose `openspec/.run/queue-approval.md` is the row's text
- **THEN** it returns `None`:

| Text |
|---|
| no file |
| `---\napprover: a\nitems: {}\n---\n` |
| `---\napproved_at: t\nitems: {}\n---\n` |
| `---\napproved_at: t\napprover: a\nitems: []\n---\n` |
| `---\napproved_at: t\napprover: a\nitems:\n  a: [x]\n---\n` |
| `---\napproved_at: [\n---\n` |

#### Scenario: Item approval
- **WHEN** `item_approval` checks the slug `a` with the hash `sha256:1` against the row's record
- **THEN** it returns the row's approval:

| Record | Approval |
|---|---|
| none | `Unapproved` |
| entries `b` `sha256:1` | `Unapproved` |
| entries `a` `sha256:1` | `Approved` |
| entries `a` `sha256:2` | `Changed` |

### Requirement: Queue item hashes
`read_queue_entries(project_root: &Path) -> Vec<QueueEntry>` in
`osq-kernel-storage` SHALL read `<project_root>/openspec/queue.md` as
"Queue item titles" does and return one `QueueEntry` per item, in file
order, with no item under the same conditions. `QueueEntry` SHALL be
public, exported from the crate root, derive `Debug`, `Clone`, `PartialEq`
and `Eq`, and hold `slug: String`, `title: String` and `hash: String`, the
hash rust-plan "Queue item hash" defines: `sha256:` followed by the 64
lowercase hexadecimal digits of the SHA-256 of the item's raw text, from the
start of its heading line up to the start of the next item's heading line
or the end of the file. `read_queue_titles` SHALL keep returning the same
titles.

#### Scenario: Queue entries carry their hash
- **WHEN** `read_queue_entries` reads a scratch project whose `openspec/queue.md` is `# q\n\n## [a] First item\n\nDepends on: nothing\n\nA brief.\n`, written with `\n` escapes
- **THEN** it returns one entry with slug `a`, title `First item` and hash `sha256:c35d97849fbe6b40784be4564395126955b5465cb25c063c92e0a37cd2609dcb`

#### Scenario: Unreadable queue has no entries
- **WHEN** `read_queue_entries` reads a scratch project with no `openspec/queue.md`, and then one whose queue holds `## [Bad Slug] Broken\n\nDepends on: nothing\n\nY.\n`
- **THEN** it returns no entry both times
