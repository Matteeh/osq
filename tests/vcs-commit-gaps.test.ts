import assert from 'node:assert/strict';
import { execFile } from 'node:child_process';
import fs from 'node:fs/promises';
import os from 'node:os';
import path from 'node:path';
import { afterEach } from 'node:test';
import { promisify } from 'node:util';
import { scenario } from '@matteeh/osq/testing';
import { DEFAULT_CONFIG } from '../src/core/foundation/config.js';
import { GitVcs } from '../src/core/vcs/git-vcs.js';

const execFileAsync = promisify(execFile);
const AUTHOR = 'Osq Bot <bot@example.com>';

const tmpDirs: string[] = [];

afterEach(async () => {
  for (const dir of tmpDirs.splice(0)) {
    await fs.rm(dir, { recursive: true, force: true });
  }
});

/** The test's own git calls ignore redirecting variables, like osq's reads. */
function cleanGitEnv(): NodeJS.ProcessEnv {
  const env = { ...process.env };
  for (const key of ['GIT_DIR', 'GIT_INDEX_FILE', 'GIT_WORK_TREE']) {
    Reflect.deleteProperty(env, key);
  }
  return env;
}

async function git(args: string[], cwd: string): Promise<string> {
  const { stdout } = await execFileAsync('git', args, { cwd, env: cleanGitEnv() });
  return stdout.trim();
}

/** A temporary repository on `main` with a local identity and no commits. */
async function makeTempRepo(prefix: string): Promise<string> {
  const dir = await fs.mkdtemp(path.join(os.tmpdir(), prefix));
  tmpDirs.push(dir);
  await git(['init', '-q', '-b', 'main'], dir);
  await git(['config', 'user.name', 'osq'], dir);
  await git(['config', 'user.email', 'osq@example.invalid'], dir);
  return dir;
}

/** The test's own executable hook in a repository. */
async function writeHook(root: string, name: string, body: string): Promise<void> {
  const dir = path.resolve(root, await git(['rev-parse', '--git-path', 'hooks'], root));
  const file = path.join(dir, name);
  await fs.writeFile(file, `#!/bin/sh\n${body}\n`, 'utf8');
  await fs.chmod(file, 0o755);
}

interface RenameRepo {
  readonly root: string;
  readonly base: string;
  readonly vcs: GitVcs;
}

/** A repository whose rename is staged, `gone.txt` deleted, and `record.md` new. */
async function makeRenameRepo(): Promise<RenameRepo> {
  const root = await makeTempRepo('osq-vcscommit-rename-');
  await fs.writeFile(path.join(root, 'old.txt'), 'a\n', 'utf8');
  await fs.writeFile(path.join(root, 'gone.txt'), 'g\n', 'utf8');
  await git(['add', '-A'], root);
  await git(['commit', '-qm', 'base'], root);
  const base = await git(['rev-parse', 'HEAD'], root);
  await git(['mv', 'old.txt', 'new.txt'], root);
  await fs.rm(path.join(root, 'gone.txt'));
  await fs.writeFile(path.join(root, 'record.md'), 'r\n', 'utf8');
  return { root, base, vcs: new GitVcs(root, DEFAULT_CONFIG) };
}

interface RefusedRepo {
  readonly root: string;
  readonly base: string;
  readonly before: string;
  readonly vcs: GitVcs;
}

/** A repository with one unstaged, one staged and one untracked edit and a refusing hook. */
async function makeRefusedRepo(): Promise<RefusedRepo> {
  const root = await makeTempRepo('osq-vcscommit-refused-');
  await fs.writeFile(path.join(root, 'a.txt'), 'one\n', 'utf8');
  await fs.writeFile(path.join(root, 'b.txt'), 'b\n', 'utf8');
  await git(['add', '-A'], root);
  await git(['commit', '-qm', 'base'], root);
  const base = await git(['rev-parse', 'HEAD'], root);
  await fs.writeFile(path.join(root, 'a.txt'), 'one\ntwo\n', 'utf8');
  await fs.writeFile(path.join(root, 'b.txt'), 'b2\n', 'utf8');
  await git(['add', '--', 'b.txt'], root);
  await fs.writeFile(path.join(root, 'c.txt'), 'c\n', 'utf8');
  await writeHook(root, 'pre-commit', 'exit 1');
  const vcs = new GitVcs(root, DEFAULT_CONFIG);
  return { root, base, before: await vcs.indexDigest(), vcs };
}

scenario(
  'version-control',
  'Commit keeps a staged rename',
  {
    covers: (vcs: GitVcs, paths: string[], message: string, author: string) =>
      vcs.commit(paths, message, author),
  },
  async ({ run, then }) => {
    const { root, base, vcs } = await makeRenameRepo();
    const sha = await run(vcs, ['gone.txt', 'new.txt', 'old.txt', 'record.md'], 'keep', AUTHOR);

    await then(
      "HEAD is one new commit on `base` whose tree holds `new.txt` with `old.txt`'s content and `record.md`, and neither `old.txt` nor `gone.txt`, and `status` is empty",
      async () => {
        assert.equal((await vcs.head()).sha, sha);
        assert.equal(await git(['rev-parse', `${sha}^`], root), base);
        const tree = (await git(['ls-tree', '-r', '--name-only', sha], root)).split('\n');
        assert.ok(tree.includes('new.txt'), 'the tree holds new.txt');
        assert.ok(tree.includes('record.md'), 'the tree holds record.md');
        assert.ok(!tree.includes('old.txt'), 'the tree lacks old.txt');
        assert.ok(!tree.includes('gone.txt'), 'the tree lacks gone.txt');
        assert.equal(await git(['show', `${sha}:new.txt`], root), 'a');
        assert.equal(await git(['show', `${sha}:record.md`], root), 'r');
        assert.deepEqual(await vcs.status(), []);
      },
    );
  },
);

scenario(
  'version-control',
  'Refused commit restores the index',
  {
    covers: (vcs: GitVcs, paths: string[], message: string, author: string) =>
      vcs.commit(paths, message, author),
  },
  async ({ run, then }) => {
    const { base, before, vcs } = await makeRefusedRepo();
    const outcome = await run(vcs, ['a.txt', 'c.txt'], 'keep', AUTHOR).then(
      (sha) => ({ sha, error: undefined }),
      (error: unknown) => ({ sha: undefined, error }),
    );

    await then(
      'it fails, HEAD is `base`, `indexDigest` equals its value before the call, and `status` gives ` M a.txt`, `M  b.txt` and `?? c.txt`',
      async () => {
        assert.ok(outcome.error instanceof Error, String(outcome.error));
        assert.equal((await vcs.head()).sha, base);
        assert.equal(await vcs.indexDigest(), before);
        assert.deepEqual(await vcs.status(), [
          { path: 'a.txt', code: ' M' },
          { path: 'b.txt', code: 'M ' },
          { path: 'c.txt', code: '??' },
        ]);
      },
    );
  },
);
