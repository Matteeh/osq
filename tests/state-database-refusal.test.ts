import assert from 'node:assert/strict';
import fs from 'node:fs/promises';
import os from 'node:os';
import path from 'node:path';
import { after, describe, it } from 'node:test';
import { runCli } from '../src/cli/run.js';
import { refuseStateDatabase } from '../src/cli/state-database.js';

const root = await fs.mkdtemp(path.join(os.tmpdir(), 'osq-state-database-'));
after(() => fs.rm(root, { recursive: true, force: true }));

const REFUSAL =
  "this project's state is in a database, which the TypeScript osq cannot read; use the Rust osq";

/** Make a project whose `osq.toml` holds `toml`, or that has none. */
async function project(name: string, toml: string | undefined): Promise<string> {
  const folder = path.join(root, name);
  await fs.mkdir(folder);
  if (toml !== undefined) await fs.writeFile(path.join(folder, 'osq.toml'), toml);
  return folder;
}

describe('cli-foundation: A project on a database', () => {
  const rows = [
    {
      name: 'a database',
      toml: '[land]\ndefault = "auto"\n\n[state]\ndatabase = "osq-1"\n',
      refused: true,
    },
    { name: 'no file', toml: undefined, refused: false },
    { name: 'no state table', toml: '[vcs]\nenabled = true\n', refused: false },
    {
      name: 'a state table without one',
      toml: '[state]\nkeepBackups = 2\n\n[x]\ndatabase = "a"\n',
      refused: false,
    },
    { name: 'the line as a comment', toml: '[state]\n# database = "osq-1"\n', refused: false },
  ] as const;

  for (const row of rows) {
    it(`${row.refused ? 'refuses' : 'accepts'} a project with ${row.name}`, async () => {
      const check = refuseStateDatabase(await project(row.name, row.toml));
      if (row.refused) await assert.rejects(check, { message: REFUSAL });
      else await check;
    });
  }

  it('refuses before a local command does anything', async (context) => {
    const folder = await project('command', '[state]\ndatabase = "osq-1"\n');
    const printed: string[] = [];
    context.mock.method(process.stderr, 'write', (text: string) => printed.push(text) > 0);
    const before = { folder: process.cwd(), server: process.env.OSQ_SERVER };
    Reflect.deleteProperty(process.env, 'OSQ_SERVER');
    process.chdir(folder);
    try {
      for (const command of [['status'], ['new', 'a-change'], []]) {
        printed.length = 0;
        await runCli(['node', 'osq', ...command]);
        assert.equal(process.exitCode, 1, `osq ${command.join(' ')}`);
        assert.equal(printed.join(''), `${REFUSAL}\n`);
        process.exitCode = undefined;
      }
    } finally {
      process.chdir(before.folder);
      if (before.server !== undefined) process.env.OSQ_SERVER = before.server;
    }
    assert.deepEqual(await fs.readdir(folder), ['osq.toml']);
  });
});
