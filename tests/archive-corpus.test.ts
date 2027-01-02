import assert from 'node:assert/strict';
import { execFileSync, spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { after, describe, it } from 'node:test';
import { fileURLToPath } from 'node:url';

const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const scratch = fs.mkdtempSync(path.join(os.tmpdir(), 'osq-archive-corpus-'));
after(() => fs.rmSync(scratch, { recursive: true, force: true }));

/** Run the script of the repository at `root` with the folder for the copy. */
function copy(root: string, folder: string): { code: number | null; out: string; err: string } {
  const run = spawnSync('sh', [path.join(root, 'scripts/archive-corpus.sh'), folder], {
    cwd: scratch,
    encoding: 'utf8',
  });
  return { code: run.status, out: run.stdout.trimEnd(), err: run.stderr };
}

/** Make a repository whose script names its first commit, or one it lacks. */
function repository(name: string, known: boolean): string {
  const root = path.join(scratch, name);
  const git = (...args: string[]) =>
    execFileSync('git', ['-c', 'user.name=t', '-c', 'user.email=t@t', ...args], {
      cwd: root,
      encoding: 'utf8',
    });
  for (const folder of ['decisions', 'openspec', 'scripts']) {
    fs.mkdirSync(path.join(root, folder), { recursive: true });
    fs.writeFileSync(path.join(root, folder, 'old'), 'old');
  }
  fs.writeFileSync(path.join(root, 'osq.toml'), '');
  git('init', '-q');
  git('add', '.');
  git('commit', '-qm', 'old');
  const commit = known ? git('rev-parse', 'HEAD').trim() : '0123456789'.repeat(4);
  git('rm', '-q', 'openspec/old');
  git('commit', '-qm', 'new');
  const script = fs.readFileSync(path.join(repoRoot, 'scripts/archive-corpus.sh'), 'utf8');
  const changed = script.replace(/^commit=[0-9a-f]{40}$/m, `commit=${commit}`);
  assert.ok(changed.includes(commit), 'the script names a full commit hash');
  fs.writeFileSync(path.join(root, 'scripts/archive-corpus.sh'), changed);
  return root;
}

describe('rust-core: The copy of the archive', () => {
  it('holds the files of the commit and is made once', () => {
    const root = repository('known', true);
    const first = copy(root, 'copies');
    assert.equal(first.code, 0, first.err);
    assert.equal(path.dirname(first.out), path.join(fs.realpathSync(scratch), 'copies'));
    assert.deepEqual(fs.readdirSync(first.out).sort(), ['decisions', 'openspec', 'osq.toml']);
    assert.equal(fs.readFileSync(path.join(first.out, 'openspec/old'), 'utf8'), 'old');

    fs.writeFileSync(path.join(first.out, 'mark'), '');
    assert.deepEqual(copy(root, 'copies'), first, 'the second call gives the same folder');
    assert.ok(fs.existsSync(path.join(first.out, 'mark')), 'and makes no new one');
    assert.deepEqual(fs.readdirSync(path.join(scratch, 'copies')), [path.basename(first.out)]);
  });

  it('names the commit a shallow clone lacks', () => {
    const run = copy(repository('shallow', false), 'none');
    assert.equal(run.code, 1);
    assert.equal(run.err, 'the corpus tests need commit 012345678; run git fetch --unshallow\n');
    assert.deepEqual(fs.readdirSync(path.join(scratch, 'none')), []);
  });
});
