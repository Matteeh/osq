# Spec Delta: rust-remote

## Purpose

The Rust remote kernel: the client that runs a command on an osq server on
another machine, and the copies of plans it keeps meanwhile.

## ADDED Requirements

### Requirement: Code ownership
<!-- source: crates/kernel/remote/** -->
The rust-remote capability SHALL own the `osq-kernel-remote` crate: its
manifest, its source and its tests.

#### Scenario: Remote crate ownership
- **WHEN** file ownership is resolved for the remote kernel
- **THEN** system maps `crates/kernel/remote/**` to rust-remote

### Requirement: Server address
`Server::read(value) -> Result<Option<Server>, RemoteError>` SHALL read the
value of `OSQ_SERVER`: none for a blank one, and a server for
`http(s)://<host>/p/<project>`, with or without a last `/` and with spaces
around it. The host may have a port. A name, a password, a query or a fragment
SHALL be refused, like any other text, with `OSQ_SERVER must look like
https://<host>/p/<project>/: <value>`.

#### Scenario: Server values
- **WHEN** a test reads the row's value
- **THEN** it gives the row's result:

| Value | Result |
|---|---|
| empty, two spaces | none |
| `https://box.example.ts.net/p/osq`, ` http://127.0.0.1:4174/p/osq-server/ `, `http://localhost:1/p/a_b.c` | a server |
| `box`, `ftp://box/p/a`, `https://box`, `https://box/a`, `https://box/p/`, `https://box/p/a/b` | the error |
| `https://box/p/a?x=1`, `https://box/p/a#x`, `https://box/p/-a`, `https://me:secret@box/p/a`, `https:///p/a` | the error |

### Requirement: Remote command
`run(server, home, command, args) -> Result<Printed, RemoteError>` SHALL run
one call of a command on the server and give what it printed there. It reads
the token with a GET of `api/commands` below the project, then sends a POST
there with the `Origin` of the server, the token as `X-Osq-Token`, and
`{"command", "args"}` with the arguments unchanged. A call whose rust-core
`access_of` is `Local` SHALL ask no server. No request has a time limit,
because a command takes as long as it takes.

#### Scenario: A command on the server
- **WHEN** `show 1 --json` runs on a server that gives the token `t0` and then `out`, `err` and the code 3
- **THEN** the server is asked for the token and then gets the POST with that origin, that token, `application/json` and both arguments, and the call gives those two texts and the code

#### Scenario: A local call
- **WHEN** a `Local` command `watch` runs with `--worker`, and `plan` with a local argument `--here`
- **THEN** each fails with `osq watch` or `osq plan --here` and ` runs only locally; unset OSQ_SERVER to run it here, or run it on the server`, and no connection is opened

### Requirement: Remote errors
`RemoteError` SHALL be one line of text that says what to look at. An answer
that is not a success SHALL give its `error`, or the status's own name. All but
the errors of "Server address" and "A local call" name the server or the folder:

| Case | Text |
|---|---|
| no connection | `could not reach the osq server at <address>: <reason>` |
| a refusal | `the osq server at <address> refused the request (<status>): <reason>` |
| a success that is not the document it should be | `<address> does not answer like an osq server that runs commands` |
| a copy that cannot be read or written | `cannot use <folder>: <reason>` |

#### Scenario: Answers that are no result
- **WHEN** a command runs on a server that refuses it with 403 and `not allowed: x`, gives the token with 502 and HTML, with 200 and HTML, or with 200 and `{}`, gives a result with a member missing or a text as the code, or no longer listens
- **THEN** each fails with the text of its case and the server's address, and the 502 has `Bad Gateway` as its reason

### Requirement: Working copies
A planner on another machine works on a copy of the change in
`<home>/.osq/remote/<host>/<project>/<folder>`, with `-` for each `:` of the
host.

After a `plan` that ends with the code 0 and prints a handoff, `run` SHALL read
the change's files from `api/files/<folder>`, make the copy exactly those files
through rust-storage "Plan file sets", put the copy's path wherever the output
has the server's folder, and leave out the handoff's last line about Claude
Code, whose command reads the server's folder. With `-p` or `--print`, with
another output, or with a folder that is not one plain name, it SHALL give the
output as it is and write nothing.

Before a `lint`, `run` SHALL send the files of the copy that each argument
names, as rust-core "Change ids" reads it, with a PUT of the same path. An
argument that names no copy is left to the server. A refusal SHALL end the call
before the lint.

#### Scenario: A plan fetches its files
- **WHEN** `plan 7` prints a line and a handoff for `007-a`, and an older copy of it has a file `old.md`
- **THEN** the copy holds exactly the server's files, and the output is the same text with the copy's path twice and without the Claude Code line

#### Scenario: Plans without a copy
- **WHEN** `plan 7` runs with `-p`, `--print` or `--run`, ends with the code 1, or hands off `../007-a`, `..` or `007-a/x`; and then the server gives the path `../x`, a number as a text, or no files
- **THEN** the first group gives the output unchanged and writes no folder, and the others fail with `path outside the change folder: ../x` and `the server gave no files for change 007-a`

#### Scenario: A lint sends its copies
- **WHEN** `lint 7 --json 9` runs with copies of `007-a` and `008-b`, and then again on a server that refuses the upload with 409
- **THEN** the first sends the files of `007-a` without its `.run/` and then the command, and the second fails with the server's reason and sends no command
