# Spec Delta: rust-land

## MODIFIED Requirements

### Requirement: Land arguments
`LandFeature::run` SHALL return `FeatureError::unknown_command` with the
invocation's command for any command but `land`, `sync` and `message`,
and `FeatureError::usage("<command>", "expected one change id, got <n>")`
for a `land`, `sync` or `message` invocation with `n` arguments when `n`
is not 1, before it reads any file. After its id, `land` alone SHALL also take
`--publish`, which an osq server adds as "Land publishes" says and which is not
in its usage. Every other failure of `land` SHALL be
`FeatureError::failed` with the command `land` and the message the other
land requirements name; every other failure of `sync` and `message` SHALL
be `FeatureError::failed` with that command and the message "Sync
command" or "Message command" names.

#### Scenario: Land argument errors
- **WHEN** a test runs the invocation in the row with a root that holds no files
- **THEN** it gives the row's error:

| Invocation | Error |
|---|---|
| `land` with no args | `Usage` error displayed `usage of land: expected one change id, got 0` |
| `land` with args `1`, `2` | `Usage` error displayed `usage of land: expected one change id, got 2` |
| `archive` with args `1` | `UnknownCommand` error displayed `unknown command: archive` |

#### Scenario: Sync and message argument errors
- **WHEN** a test runs the invocation in the row with a root that holds no files
- **THEN** it gives the row's error, and the root still holds no files:

| Invocation | Error |
|---|---|
| `sync` with no args | `Usage` error displayed `usage of sync: expected one change id, got 0` |
| `sync` with args `1`, `2` | `Usage` error displayed `usage of sync: expected one change id, got 2` |
| `message` with no args | `Usage` error displayed `usage of message: expected one change id, got 0` |
| `message` with args `1`, `2` | `Usage` error displayed `usage of message: expected one change id, got 2` |

## ADDED Requirements

### Requirement: Land publishes
With `--publish`, `land` SHALL keep `origin` and the default branch the same, as
ADR 014 section 4 and TypeScript's server say. After it knows the default
branch and before it looks for the change, it SHALL:

1. refuse a checkout on another branch, with the text of "Land refusals";
2. fetch the default branch from `origin`, or fail with `Could not fetch
   origin/<branch>; nothing was landed`, a newline and git's failure;
3. fast-forward a checkout that `origin` is ahead of, or fail with `Could not
   update <branch> to origin/<branch>, which changes files with uncommitted
   edits: <paths>; nothing was landed`;
4. refuse two branches that each hold commits of their own, with `<branch> and
   origin/<branch> have diverged; nothing was landed. Merge origin/<branch> into
   <branch> on the server, then run osq land <id> again`.

It SHALL push the land's commit to `origin` before the checkout moves to it, and
when `origin` rejects the push fail with `origin/<branch> moved while landing;
run osq land <id> again`, with nothing landed. For a change that has already
landed it SHALL push the checkout's commit when `origin` does not have it. `<id>`
is the change as the command names it.

The output SHALL start with `Updated <branch> to origin/<branch>` and `Pushed
<commit> to origin/<branch>`, each on a line of its own and only when it
happened. Without `--publish`, `land` reaches no other machine.

#### Scenario: Server land publishes
- **WHEN** someone pushed to a bare `origin`, and a test runs `land 1 --publish` twice
- **THEN** the first says `Updated`, `Pushed` and `Landed` in that order, `origin` has the land's commit, whose parent is the one that was pushed, and the second says that the change has already landed and pushes nothing

#### Scenario: Server publishes a landed change
- **WHEN** the change landed without `--publish`, and a test runs `land 1 --publish`
- **THEN** the output starts with `Pushed` and then says that it has already landed, and `origin` has the commit

#### Scenario: Server land stops
- **WHEN** a test runs `land 1 --publish` where both branches have commits of their own, where `origin` changes a file with an uncommitted edit, on another branch, where a hook of `origin` refuses the push, or where `origin` cannot be reached
- **THEN** it fails with the text of that case, the hook's with git's failure of the push, and neither the checkout's branch nor `origin` moves

#### Scenario: Origin moves during a land
- **WHEN** someone pushes to `origin` between the fetch and the push of a `land 1 --publish`, and the same command runs again
- **THEN** the first fails with `origin/main moved while landing; run osq land 1 again` and lands and pushes nothing, and the second lands and publishes
