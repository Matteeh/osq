import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import fs from 'node:fs/promises';
import os from 'node:os';
import path from 'node:path';
import { afterEach, describe, it } from 'node:test';
import { fileURLToPath } from 'node:url';

const SOURCE_SCRIPT = path.resolve(
  fileURLToPath(new URL('../scripts/install-osq.sh', import.meta.url)),
);

const FAKE_CARGO = `#!/bin/sh
set -eu
if [ "\${FAKE_CARGO_FAIL:-}" = 1 ]; then
  exit 101
fi
target="\${CARGO_TARGET_DIR:-target}/release"
mkdir -p "$target"
cat > "$target/osq" <<'PROGRAM'
#!/bin/sh
printf 'rust'
for arg in "$@"; do printf ' [%s]' "$arg"; done
printf '\\n'
PROGRAM
chmod +x "$target/osq"
`;

const FAKE_TS = "console.log('ts ' + JSON.stringify(process.argv.slice(2)));\n";

const scratchDirs: string[] = [];

afterEach(async () => {
  for (const dir of scratchDirs.splice(0)) {
    await fs.rm(dir, { recursive: true, force: true });
  }
});

interface Scratch {
  readonly base: string;
  readonly repo: string;
  readonly script: string;
  readonly binDir: string;
  readonly targetDir: string;
  readonly fakeCargoDir: string;
  readonly linkedTarget: string;
}

interface RunResult {
  readonly status: number | null;
  readonly stdout: string;
  readonly stderr: string;
}

interface FileState {
  readonly ino: number;
  readonly content: string;
}

async function makeScratch(): Promise<Scratch> {
  const base = await fs.mkdtemp(path.join(os.tmpdir(), 'osq install '));
  scratchDirs.push(base);
  const repo = path.join(base, 'my repo');
  const script = path.join(repo, 'scripts', 'install-osq.sh');
  await fs.mkdir(path.dirname(script), { recursive: true });
  await fs.writeFile(script, await fs.readFile(SOURCE_SCRIPT), 'utf8');
  await fs.chmod(script, 0o755);
  const dist = path.join(repo, 'dist', 'cli');
  await fs.mkdir(dist, { recursive: true });
  await fs.writeFile(path.join(dist, 'bin.js'), FAKE_TS, 'utf8');
  const uiDist = path.join(repo, 'ui', 'dist');
  await fs.mkdir(uiDist, { recursive: true });
  await fs.writeFile(path.join(uiDist, 'index.html'), '<!doctype html>\n', 'utf8');
  const fakeCargoDir = path.join(base, 'fake bin');
  await fs.mkdir(fakeCargoDir, { recursive: true });
  const cargo = path.join(fakeCargoDir, 'cargo');
  await fs.writeFile(cargo, FAKE_CARGO, 'utf8');
  await fs.chmod(cargo, 0o755);
  const binDir = path.join(base, 'bin dir');
  const targetDir = path.join(base, 'target dir');
  const linkedTarget = path.join(base, 'linked program');
  await fs.writeFile(linkedTarget, '#!/bin/sh\necho linked\n', 'utf8');
  await fs.chmod(linkedTarget, 0o755);
  return { base, repo, script, binDir, targetDir, fakeCargoDir, linkedTarget };
}

function runScript(scratch: Scratch, args: string[], env: NodeJS.ProcessEnv = {}): RunResult {
  const result = spawnSync('sh', [scratch.script, ...args], {
    cwd: scratch.repo,
    encoding: 'utf8',
    env: {
      ...process.env,
      PATH: `${scratch.fakeCargoDir}:${process.env.PATH ?? ''}`,
      OSQ_BIN_DIR: scratch.binDir,
      CARGO_TARGET_DIR: scratch.targetDir,
      FAKE_CARGO_FAIL: '',
      ...env,
    },
  });
  return {
    status: result.status,
    stdout: String(result.stdout ?? ''),
    stderr: String(result.stderr ?? ''),
  };
}

function runProgram(file: string, args: string[]): string {
  const result = spawnSync(file, args, { encoding: 'utf8' });
  assert.equal(result.status, 0, `running ${file}: ${String(result.stderr ?? '')}`);
  return String(result.stdout ?? '');
}

function expectedRust(args: string[]): string {
  return `rust${args.map((arg) => ` [${arg}]`).join('')}\n`;
}

function expectedTs(args: string[]): string {
  return `ts ${JSON.stringify(args)}\n`;
}

async function listBin(scratch: Scratch): Promise<string[]> {
  try {
    return (await fs.readdir(scratch.binDir)).sort();
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code === 'ENOENT') return [];
    throw error;
  }
}

async function inode(file: string): Promise<number> {
  return (await fs.stat(file)).ino;
}

async function snapshotBin(scratch: Scratch): Promise<Record<string, FileState>> {
  const names = await listBin(scratch);
  const entries = await Promise.all(
    names.map(async (name) => {
      const file = path.join(scratch.binDir, name);
      return [name, { ino: await inode(file), content: await fs.readFile(file, 'utf8') }] as const;
    }),
  );
  return Object.fromEntries(entries);
}

async function installDefault(scratch: Scratch): Promise<void> {
  const result = runScript(scratch, []);
  assert.equal(result.status, 0, result.stderr);
}

describe('rust-cli: Install puts Rust first', () => {
  it('makes osq the Rust program and osq-ts the TypeScript one without following the old link', async () => {
    const scratch = await makeScratch();
    await fs.mkdir(scratch.binDir, { recursive: true });
    const linked = path.join(scratch.binDir, 'osq');
    await fs.symlink(scratch.linkedTarget, linked);
    const linkedBefore = await fs.readFile(scratch.linkedTarget, 'utf8');

    const result = runScript(scratch, []);

    assert.equal(result.status, 0, result.stderr);
    assert.deepEqual(await listBin(scratch), ['osq', 'osq-ts']);
    assert.equal((await fs.lstat(path.join(scratch.binDir, 'osq'))).isSymbolicLink(), false);
    assert.equal(await fs.readFile(scratch.linkedTarget, 'utf8'), linkedBefore);
    const args = ['one', 'two words'];
    assert.equal(runProgram(path.join(scratch.binDir, 'osq'), args), expectedRust(args));
    assert.equal(runProgram(path.join(scratch.binDir, 'osq-ts'), args), expectedTs(args));
    const repo = await fs.realpath(scratch.repo);
    assert.equal(
      await fs.readFile(path.join(scratch.binDir, 'osq-ts'), 'utf8'),
      `#!/bin/sh\nexec node "${repo}/dist/cli/bin.js" "$@"\n`,
    );
  });
});

describe('rust-cli: Way back to TypeScript', () => {
  it('turns osq into TypeScript and osq-rs into Rust, then turns around again', async () => {
    const scratch = await makeScratch();
    await installDefault(scratch);

    const back = runScript(scratch, ['--back']);
    assert.equal(back.status, 0, back.stderr);
    assert.deepEqual(await listBin(scratch), ['osq', 'osq-rs']);
    const args = ['one', 'two words'];
    assert.equal(runProgram(path.join(scratch.binDir, 'osq'), args), expectedTs(args));
    assert.equal(runProgram(path.join(scratch.binDir, 'osq-rs'), args), expectedRust(args));

    await installDefault(scratch);
    assert.deepEqual(await listBin(scratch), ['osq', 'osq-ts']);
    assert.equal(runProgram(path.join(scratch.binDir, 'osq'), args), expectedRust(args));
    assert.equal(runProgram(path.join(scratch.binDir, 'osq-ts'), args), expectedTs(args));
  });
});

describe('rust-cli: Update keeps the names', () => {
  const table = [
    { before: 'none', programs: [], replaced: [] },
    { before: 'no argument', programs: ['osq', 'osq-ts'], replaced: ['osq'] },
    { before: '--back', programs: ['osq', 'osq-rs'], replaced: ['osq-rs'] },
  ] as const;

  for (const row of table) {
    it(`after ${row.before}, keeps ${row.programs.join(', ') || 'nothing'}`, async () => {
      const scratch = await makeScratch();
      if (row.before === 'no argument') await installDefault(scratch);
      if (row.before === '--back') {
        const back = runScript(scratch, ['--back']);
        assert.equal(back.status, 0, back.stderr);
      }
      const before = await snapshotBin(scratch);

      const result = runScript(scratch, ['--update']);

      assert.equal(result.status, 0, result.stderr);
      assert.deepEqual(await listBin(scratch), [...row.programs]);
      if (row.before === 'none') {
        assert.notEqual(`${result.stdout}${result.stderr}`.trim(), '');
        return;
      }
      for (const name of row.programs) {
        const now = await inode(path.join(scratch.binDir, name));
        if ((row.replaced as readonly string[]).includes(name)) {
          assert.notEqual(now, before[name]?.ino, `${name} should be a new file`);
        } else {
          assert.equal(now, before[name]?.ino, `${name} should be left alone`);
        }
      }
    });
  }
});

describe('rust-cli: Install without a dashboard', () => {
  const rows = [
    { label: 'no argument', args: [], afterInstall: false },
    { label: '--back', args: ['--back'], afterInstall: false },
    { label: '--update', args: ['--update'], afterInstall: true },
  ] as const;

  for (const row of rows) {
    it(`refuses ${row.label} when ui/dist/index.html is missing`, async () => {
      const scratch = await makeScratch();
      if (row.afterInstall) {
        await installDefault(scratch);
        await fs.rm(scratch.targetDir, { recursive: true, force: true });
      }
      await fs.rm(path.join(scratch.repo, 'ui', 'dist', 'index.html'));
      const before = await snapshotBin(scratch);

      const result = runScript(scratch, [...row.args]);

      assert.equal(result.status, 1);
      assert.equal(result.stderr, 'the dashboard is not built; run pnpm build first\n');
      assert.deepEqual(await snapshotBin(scratch), before);
      await assert.rejects(fs.access(scratch.targetDir));
    });
  }
});

describe('rust-cli: Install refuses', () => {
  it('rejects --nope with the usage line and installs nothing', async () => {
    const scratch = await makeScratch();

    const result = runScript(scratch, ['--nope']);

    assert.equal(result.status, 2);
    assert.equal(result.stderr, 'usage: sh scripts/install-osq.sh [--back | --update]\n');
    assert.deepEqual(await listBin(scratch), []);
    await assert.rejects(fs.access(scratch.targetDir));
  });

  const failures = [
    { label: 'no argument', args: [] },
    { label: '--back', args: ['--back'] },
    { label: '--update', args: ['--update'] },
  ] as const;

  for (const row of failures) {
    it(`stops on a failed build for ${row.label} and leaves installed programs as they were`, async () => {
      const scratch = await makeScratch();
      await installDefault(scratch);
      const before = await snapshotBin(scratch);

      const result = runScript(scratch, [...row.args], { FAKE_CARGO_FAIL: '1' });

      assert.equal(result.status, 101, result.stderr);
      assert.deepEqual(await snapshotBin(scratch), before);
      assert.deepEqual(await listBin(scratch), ['osq', 'osq-ts']);
    });
  }
});
