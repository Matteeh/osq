import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import fs from 'node:fs/promises';
import os from 'node:os';
import path from 'node:path';
import { describe, it } from 'node:test';
import { fileURLToPath } from 'node:url';

const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');

/**
 * Answers `--version` with `CARGO_VERSION_TEXT` and `nextest --version` with the
 * pinned release, neither recorded, records each other cargo invocation, and
 * exits with the parity, mutants or zero status it is given.
 */
const CARGO_STUB = `#!/bin/sh
if [ "\${1:-}" = "--version" ]; then
  printf '%s\\n' "\${CARGO_VERSION_TEXT}"
  exit 0
fi
if [ "\${1:-}" = "nextest" ] && [ "\${2:-}" = "--version" ]; then
  printf '%s\\n' 'cargo-nextest 0.9.152 (stub)'
  exit 0
fi
printf '%s\\n' "$*" >> "$CARGO_LOG_FILE"
case "$*" in
  *--features*parity*) exit "\${CARGO_PARITY_STATUS:-0}" ;;
esac
if [ "\${1:-}" = "mutants" ]; then
  exit "\${CARGO_MUTANTS_STATUS:-0}"
fi
exit 0
`;

const FORMAT_COMMAND = 'fmt --all --check';
const CLIPPY_COMMAND = 'clippy --workspace --all-targets --locked -- -D warnings';
const DOC_COMMAND = 'doc --workspace --no-deps --locked';
const TEST_COMMAND = 'nextest run --workspace --locked --run-ignored all';
const DOCTEST_COMMAND = 'test --workspace --doc --locked';
const PARITY_CLIPPY_COMMAND =
  'clippy -p osq-kernel-specs --features parity --all-targets --locked -- -D warnings';
const PARITY_TEST_COMMAND =
  'test -p osq-kernel-specs --features parity --test openspec_validate_parity_corpus --test openspec_archive_parity_corpus --locked -- --include-ignored';
const SKIP_UNSET_LINE = 'OpenSpec parity not run: OSQ_DIFF is not set';
const SKIP_OTHER_LINE =
  'OpenSpec parity not run: the diff touches nothing under crates/kernel/specs/';
const PINNED_VERSION = 'cargo 1.99.1 (stub)';

interface RunResult {
  readonly code: number | null;
  readonly stdout: string;
  readonly stderr: string;
}

/** A temporary folder holding the recording cargo stub, logs, diffs and OpenSpec stubs. */
interface Stub {
  readonly log: string;
  readonly coreDiff: string;
  readonly specsDiff: string;
  readonly openspec: string;
  readonly missingOpenSpec: string;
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
  const dir = await fs.mkdtemp(path.join(os.tmpdir(), 'osq-verify-parity-'));
  try {
    const cargo = path.join(dir, 'cargo');
    await fs.writeFile(cargo, CARGO_STUB);
    await fs.chmod(cargo, 0o755);

    const log = path.join(dir, 'cargo.log');
    await fs.writeFile(log, '');

    const coreDiff = path.join(dir, 'core.diff');
    await fs.writeFile(coreDiff, 'diff --git a/crates/core/src/lib.rs b/crates/core/src/lib.rs\n');
    const specsDiff = path.join(dir, 'specs.diff');
    await fs.writeFile(
      specsDiff,
      'diff --git a/crates/kernel/specs/src/lib.rs b/crates/kernel/specs/src/lib.rs\n',
    );

    const openspec = path.join(dir, 'openspec');
    await fs.writeFile(openspec, '#!/bin/sh\nexit 0\n');
    await fs.chmod(openspec, 0o755);

    const env: NodeJS.ProcessEnv = Object.fromEntries(
      Object.entries(process.env).filter(
        ([key]) => key !== 'OSQ_DIFF' && key !== 'OSQ_OPENSPEC_BIN',
      ),
    );
    env.PATH = `${dir}${path.delimiter}${env.PATH ?? ''}`;
    env.CARGO_LOG_FILE = log;
    env.CARGO_MUTANTS_STATUS = '0';
    env.CARGO_PARITY_STATUS = '0';
    env.CARGO_VERSION_TEXT = PINNED_VERSION;

    return await fn({
      log,
      coreDiff,
      specsDiff,
      openspec,
      missingOpenSpec: path.join(dir, 'missing-openspec'),
      env,
    });
  } finally {
    await fs.rm(dir, { recursive: true, force: true });
  }
}

/** The cargo invocations the stub recorded, in order. */
async function recordedCommands(log: string): Promise<readonly string[]> {
  const text = await fs.readFile(log, 'utf8');
  return text.split('\n').filter((line) => line.length > 0);
}

describe('rust-core: Parity step by diff', () => {
  const rows = [
    {
      name: 'an unset OSQ_DIFF',
      diff: 'unset',
      openspec: 'stub',
      code: 0,
      after: 'none',
      line: SKIP_UNSET_LINE,
    },
    {
      name: 'a diff of crates/core/src/lib.rs',
      diff: 'core',
      openspec: 'stub',
      code: 0,
      after: 'mutants',
      line: SKIP_OTHER_LINE,
    },
    {
      name: 'a diff of crates/kernel/specs/src/lib.rs',
      diff: 'specs',
      openspec: 'stub',
      code: 0,
      after: 'parity',
      line: null,
    },
    {
      name: 'a diff of crates/kernel/specs/src/lib.rs and a missing OpenSpec',
      diff: 'specs',
      openspec: 'missing',
      code: 1,
      after: 'none',
      line: 'OpenSpec parity needs the pinned OpenSpec at',
    },
  ] as const;

  for (const row of rows) {
    it(`runs the parity step for ${row.name}`, async () => {
      await withStub(async (stub) => {
        const diff = row.diff === 'core' ? stub.coreDiff : stub.specsDiff;
        if (row.diff !== 'unset') stub.env.OSQ_DIFF = diff;
        if (row.openspec === 'missing') stub.env.OSQ_OPENSPEC_BIN = stub.missingOpenSpec;
        else stub.env.OSQ_OPENSPEC_BIN = stub.openspec;

        const result = await runVerify(stub.env);
        assert.equal(result.code, row.code, `exit code for ${row.name}`);

        const output = `${result.stdout}${result.stderr}`;
        if (row.line === null) {
          assert.equal(
            output.includes('OpenSpec parity'),
            false,
            `output must hold no parity line: ${output}`,
          );
        } else if (row.openspec === 'missing') {
          const expected = `${row.line} ${stub.missingOpenSpec}; run pnpm install`;
          assert.ok(output.includes(expected), `output must hold "${expected}"`);
        } else {
          assert.ok(output.includes(row.line), `output must hold "${row.line}"`);
        }

        const commands = await recordedCommands(stub.log);
        assert.deepEqual(
          commands.slice(0, 5),
          [FORMAT_COMMAND, CLIPPY_COMMAND, DOC_COMMAND, TEST_COMMAND, DOCTEST_COMMAND],
          'the workspace checks run before the parity step',
        );
        const after = commands.slice(5);
        const mutantsPrefix = 'mutants --workspace --jobs 4 --output ';
        switch (row.after) {
          case 'none':
            assert.deepEqual(after, [], `no cargo call after the workspace tests for ${row.name}`);
            break;
          case 'mutants':
            assert.equal(after.length, 1, 'only the mutation check runs after the tests');
            assert.ok((after[0] ?? '').startsWith(mutantsPrefix));
            assert.ok((after[0] ?? '').includes(`--in-diff ${diff}`));
            break;
          case 'parity':
            assert.equal(after.length, 3, 'the parity step then the mutation check run');
            assert.equal(after[0], PARITY_CLIPPY_COMMAND, 'the parity clippy call runs first');
            assert.equal(after[1], PARITY_TEST_COMMAND, 'the parity test call runs second');
            assert.ok((after[2] ?? '').startsWith(mutantsPrefix));
            assert.ok((after[2] ?? '').includes(`--in-diff ${diff}`));
            break;
        }
      });
    });
  }
});

describe('rust-core: Parity failure fails the script', () => {
  it('exits with the parity status and makes no mutants call', async () => {
    await withStub(async (stub) => {
      stub.env.OSQ_DIFF = stub.specsDiff;
      stub.env.OSQ_OPENSPEC_BIN = stub.openspec;
      stub.env.CARGO_PARITY_STATUS = '3';

      const result = await runVerify(stub.env);
      assert.equal(result.code, 3);

      const commands = await recordedCommands(stub.log);
      assert.equal(
        commands.some((command) => command.startsWith('mutants ')),
        false,
        'a failing parity check stops the script before the mutation check',
      );
    });
  });
});
