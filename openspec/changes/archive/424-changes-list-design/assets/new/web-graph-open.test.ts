import assert from 'node:assert/strict';
import { execFile } from 'node:child_process';
import fs from 'node:fs/promises';
import os from 'node:os';
import path from 'node:path';
import { afterEach } from 'node:test';
import { promisify } from 'node:util';
import { scenario } from '@matteeh/osq/testing';
import { type OsqConfig, defineConfig } from '../src/core/foundation/config.js';
import { getWebGraph } from '../src/core/web/web-data.js';
import { buildWebFixture, writeRunningLock } from './fixtures/web/build.js';

const run = promisify(execFile);
const tmpDirs: string[] = [];

afterEach(async () => {
  for (const dir of tmpDirs.splice(0)) await fs.rm(dir, { recursive: true, force: true });
});

async function tempDir(): Promise<string> {
  const dir = await fs.mkdtemp(path.join(os.tmpdir(), 'osq-web-open-'));
  tmpDirs.push(dir);
  return dir;
}

async function git(cwd: string, ...args: string[]): Promise<void> {
  const env = { ...process.env };
  for (const key of ['GIT_DIR', 'GIT_INDEX_FILE', 'GIT_WORK_TREE']) {
    Reflect.deleteProperty(env, key);
  }
  await run('git', args, { cwd, env });
}

async function writeChange(root: string, folder: string): Promise<void> {
  const dir = path.join(root, 'openspec', 'changes', folder);
  await fs.mkdir(path.join(dir, 'tasks'), { recursive: true });
  await fs.writeFile(
    path.join(dir, 'proposal.md'),
    `---\ntitle: ${folder}\nverify: node verify.cjs\n---\n## Goal\n\nDo the thing.\n`,
  );
  await fs.writeFile(
    path.join(dir, 'tasks', '1.md'),
    '---\ntitle: A task\nverify: node verify.cjs\nscope: []\n---\n## Acceptance\n\n- [ ] works\n',
  );
}

/** The folder of each change the scenario's table names. */
const FOLDERS: Readonly<Record<string, string>> = {
  'active, not approved': '004-active',
  'archived in its worktree, not landed': '003-to-land',
  "archived in the project's own tree": '001-landed',
  rejected: '002-rejected',
};

/** A repository with one change in each place, the archived 003 in its own worktree. */
async function buildProject(): Promise<{ root: string; config: OsqConfig }> {
  const tmp = await tempDir();
  const root = path.join(tmp, 'repo');
  const tree = path.join(tmp, 'wt', '003-to-land');
  await fs.mkdir(root, { recursive: true });
  await fs.writeFile(path.join(root, 'verify.cjs'), 'process.exit(0);\n');
  await writeChange(root, 'archive/001-landed');
  await writeChange(root, 'rejected/002-rejected');
  await writeChange(root, '003-to-land');
  await writeChange(root, '004-active');
  await git(root, 'init', '-q', '-b', 'main');
  await git(root, 'config', 'user.name', 'osq');
  await git(root, 'config', 'user.email', 'osq@example.invalid');
  await git(root, 'add', '-A');
  await git(root, 'commit', '-qm', 'changes');
  await git(root, 'worktree', 'add', '-q', '-b', 'osq/003-to-land', tree);
  const changes = path.join(tree, 'openspec', 'changes');
  await fs.rename(path.join(changes, '003-to-land'), path.join(changes, 'archive', '003-to-land'));
  await git(tree, 'add', '-A');
  await git(tree, 'commit', '-qm', 'archive');
  const config = defineConfig({
    vcs: {
      enabled: true,
      author: 'osq <osq@example.invalid>',
      worktreeRoot: path.join(tmp, 'wt'),
    },
  });
  return { root, config };
}

scenario(
  'web-inspection',
  'Task states in the graph',
  { covers: getWebGraph },
  async ({ run, then }) => {
    const root = await tempDir();
    await buildWebFixture(root);
    await writeRunningLock(root, Date.now() - 9000);
    const graph = await run(root);
    await then("its node's `taskStates` are `done`, `running` and `regressed`", () => {
      const node = graph.changes.find((change) => change.folderKey === '010-active-change');
      assert.deepEqual(node?.taskStates, ['done', 'running', 'regressed']);
    });
  },
);

scenario(
  'web-inspection',
  'Next step in the graph',
  { covers: getWebGraph },
  async ({ run, each }) => {
    const { root, config } = await buildProject();
    const graph = await run(root, config);
    await each("each node's `nextStep` has this state and detail:", (row) => {
      const node = graph.changes.find((change) => change.folderKey === FOLDERS[row.change]);
      assert.ok(node, row.change);
      const cell = (text: string | null | undefined) => (text ? `\`${text}\`` : 'null');
      assert.deepEqual(
        [cell(node.nextStep?.state), cell(node.nextStep?.detail)],
        [row.state, row.detail],
      );
    });
  },
);
