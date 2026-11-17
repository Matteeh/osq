import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import fs from 'node:fs/promises';
import os from 'node:os';
import path from 'node:path';
import { describe, it } from 'node:test';
import { fileURLToPath } from 'node:url';

const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');

/**
 * Answers `--version` with `CARGO_VERSION_TEXT` and `nextest --version` with
 * `CARGO_NEXTEST_VERSION_TEXT`, exiting 101 for the latter when it is empty.
 * Neither version call is recorded; each other cargo invocation is.
 */
const CARGO_STUB = `#!/bin/sh
if [ "\${1:-}" = "--version" ]; then
  printf '%s\\n' "\${CARGO_VERSION_TEXT}"
  exit 0
fi
if [ "\${1:-}" = "nextest" ] && [ "\${2:-}" = "--version" ]; then
  if [ -z "\${CARGO_NEXTEST_VERSION_TEXT:-}" ]; then
    exit 101
  fi
  printf '%s\\n' "\${CARGO_NEXTEST_VERSION_TEXT}"
  exit 0
fi
printf '%s\\n' "$*" >> "$CARGO_LOG_FILE"
exit 0
`;

const FORMAT_COMMAND = 'fmt --all --check';
const CLIPPY_COMMAND = 'clippy --workspace --all-targets --locked -- -D warnings';
const DOC_COMMAND = 'doc --workspace --no-deps --locked';
const NEXTEST_COMMAND = 'nextest run --workspace --locked --run-ignored all';
const DOCTEST_COMMAND = 'test --workspace --doc --locked';
const PASSING_COMMANDS = [
  FORMAT_COMMAND,
  CLIPPY_COMMAND,
  DOC_COMMAND,
  NEXTEST_COMMAND,
  DOCTEST_COMMAND,
];
const PINNED_VERSION = 'cargo 1.99.1 (stub)';

interface RunResult {
  readonly code: number | null;
  readonly stdout: string;
  readonly stderr: string;
}

/** A temporary folder holding the recording cargo stub, its log and versions. */
interface Stub {
  readonly log: string;
  readonly env: NodeJS.ProcessEnv;
}

/** Run `sh scripts/verify-rust.sh` from the repository root with `env`. */
function runVerify(env: NodeJS.ProcessEnv): Promise<RunResult> {
  return new Promise((resolve, reject) => {
    const child = spawn('sh', ['scripts/verify-rust.sh'], { cwd: repoRoot, env });
    let stdout = '';
    let stderr = '';
    child.stdout.on('data', (chunk: Buffer) => {
      stdout += chunk.toString();
    });
    child.stderr.on('data', (chunk: Buffer) => {
      stderr += chunk.toString();
    });
    child.on('error', reject);
    child.on('close', (code) => resolve({ code, stdout, stderr }));
  });
}

/** Build a stub tree, run `fn` with it, then remove the tree. */
async function withStub<T>(fn: (stub: Stub) => Promise<T>): Promise<T> {
  const dir = await fs.mkdtemp(path.join(os.tmpdir(), 'osq-verify-nextest-'));
  try {
    const cargo = path.join(dir, 'cargo');
    await fs.writeFile(cargo, CARGO_STUB);
    await fs.chmod(cargo, 0o755);

    const log = path.join(dir, 'cargo.log');
    await fs.writeFile(log, '');

    const env: NodeJS.ProcessEnv = Object.fromEntries(
      Object.entries(process.env).filter(([key]) => key !== 'OSQ_DIFF'),
    );
    env.PATH = `${dir}${path.delimiter}${env.PATH ?? ''}`;
    env.CARGO_LOG_FILE = log;
    env.CARGO_VERSION_TEXT = PINNED_VERSION;

    return await fn({ log, env });
  } finally {
    await fs.rm(dir, { recursive: true, force: true });
  }
}

/** The cargo invocations the stub recorded, in order. */
async function recordedCommands(log: string): Promise<readonly string[]> {
  const text = await fs.readFile(log, 'utf8');
  return text.split('\n').filter((line) => line.length > 0);
}

describe('rust-core: Verify script checks cargo-nextest', () => {
  const rows = [
    {
      name: 'the pinned release with its commit and date',
      version: 'cargo-nextest 0.9.152 (26ebeda79 2026-11-13)',
      exit: 0,
      error: null,
    },
    { name: 'one patch ahead', version: 'cargo-nextest 0.9.153', exit: 0, error: null },
    { name: 'one minor ahead', version: 'cargo-nextest 0.10.0', exit: 0, error: null },
    { name: 'one major ahead', version: 'cargo-nextest 1.0.0', exit: 0, error: null },
    {
      name: 'one patch behind',
      version: 'cargo-nextest 0.9.151',
      exit: 1,
      error:
        'cargo-nextest 0.9.151 is older than 0.9.152; run cargo install cargo-nextest --version 0.9.152 --locked',
    },
    {
      name: 'a numerically older patch',
      version: 'cargo-nextest 0.9.99',
      exit: 1,
      error:
        'cargo-nextest 0.9.99 is older than 0.9.152; run cargo install cargo-nextest --version 0.9.152 --locked',
    },
    {
      name: 'an older minor',
      version: 'cargo-nextest 0.8.200',
      exit: 1,
      error:
        'cargo-nextest 0.8.200 is older than 0.9.152; run cargo install cargo-nextest --version 0.9.152 --locked',
    },
    {
      name: 'no version output',
      version: null,
      exit: 1,
      error:
        'cargo-nextest is not installed; run cargo install cargo-nextest --version 0.9.152 --locked',
    },
  ] as const;

  for (const row of rows) {
    it(`handles cargo nextest --version printing ${row.name}`, async () => {
      await withStub(async (stub) => {
        stub.env.CARGO_NEXTEST_VERSION_TEXT = row.version ?? '';

        const result = await runVerify(stub.env);
        assert.equal(result.code, row.exit, `exit code for ${row.name}`);

        if (row.error === null) {
          assert.equal(result.stderr, '', `no nextest error for ${row.name}`);
        } else {
          assert.ok(result.stderr.includes(row.error), `stderr must hold "${row.error}"`);
        }

        const commands = await recordedCommands(stub.log);
        if (row.exit === 0) {
          assert.deepEqual(commands, PASSING_COMMANDS, `cargo commands for ${row.name}`);
        } else {
          assert.deepEqual(commands, [], `no cargo command runs for ${row.name}`);
        }
      });
    });
  }
});
