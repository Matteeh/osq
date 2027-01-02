import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { describe, it } from 'node:test';
import { fileURLToPath } from 'node:url';

const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');

/** Prints the address space limit it runs under, then fails as a missed mutant does. */
const CARGO_STUB = `#!/bin/sh
ulimit -v
exit 2
`;

/** Run `command` from the repository root with the stub as `cargo`. */
function run(
  command: string,
  limit: string | undefined,
): { code: number | null; out: string; err: string } {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'osq-mutants-memory-'));
  try {
    fs.writeFileSync(path.join(dir, 'cargo'), CARGO_STUB, { mode: 0o755 });
    const env: NodeJS.ProcessEnv = { ...process.env };
    env.PATH = `${dir}${path.delimiter}${env.PATH ?? ''}`;
    // An undefined setting is left out of the child's environment.
    env.OSQ_MUTANTS_MEMORY_KB = limit;
    const result = spawnSync('sh', ['-c', command], { cwd: repoRoot, env, encoding: 'utf8' });
    return { code: result.status, out: result.stdout.trim(), err: result.stderr };
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
}

describe('rust-core: Mutation check memory limit', () => {
  const script = 'sh scripts/mutants-rust.sh';
  const rows = [
    { name: 'no setting', command: script, limit: undefined, expected: '10000000' },
    { name: 'a setting', command: script, limit: '8000000', expected: '8000000' },
    {
      name: 'a system that refuses',
      command: `ulimit -v 5000000; ${script}`,
      limit: undefined,
      expected: '5000000',
    },
  ] as const;

  for (const row of rows) {
    it(`runs cargo-mutants under the limit with ${row.name}`, () => {
      assert.deepEqual(run(row.command, row.limit), { code: 2, out: row.expected, err: '' });
    });
  }
});
