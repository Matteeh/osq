## ADDED Requirements

### Requirement: Inbox operation
`InboxFeature` SHALL offer one operation, `inbox`, with the summary `What
needs you, what runs, and what landed`, `Access::Read`, the path `inbox` and
no inputs. Its document SHALL equal what the feature's `inbox --json` prints
for the same project, clock and home. It SHALL read the last-look cursor as
the command does and never write it, so a page that asks again and again
still shows what landed since the person last looked. It writes nothing
else either.

A call of another operation SHALL give `FeatureError::unknown_operation`,
and whatever fails the command fails the operation with the same
`FeatureError::failed("inbox", <text>)`.

#### Scenario: Inbox operation data
- **WHEN** `InboxFeature::new()` is asked for its operations
- **THEN** it lists exactly one, with the name `inbox`, the summary `What needs you, what runs, and what landed`, the access `Read`, the path `inbox` and no inputs

#### Scenario: Inbox operation leaves the cursor
- **WHEN** `InboxFeature::at(1792843200000)` with a scratch home, whose cursor file for a fresh copy of `tests/golden/repo/` holds `{"lastLook":"2026-10-01T10:00:00.000Z"}` and one newline, answers `inbox` twice and then runs the command `inbox --json`
- **THEN** both documents and the command's output, read as JSON, equal `tests/fixtures/json-golden/repo-cursor.json`, and the cursor file is unchanged after each of the two answers

#### Scenario: Inbox operation errors
- **WHEN** the feature is called with the row's operation on a scratch project
- **THEN** it gives the row's error:

| Operation | Project | Error |
|---|---|---|
| `graph` | empty | `FeatureError::unknown_operation("graph")` |
| `inbox` | `osq.toml` holds `nope = 1` | `FeatureError::failed` for `inbox`, displayed with `inbox failed: ` first |
