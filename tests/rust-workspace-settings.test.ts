import assert from 'node:assert/strict';
import fs from 'node:fs/promises';
import path from 'node:path';
import { describe, it } from 'node:test';
import { fileURLToPath } from 'node:url';

const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const cargoPath = path.join(repoRoot, 'Cargo.toml');
const toolchainPath = path.join(repoRoot, 'rust-toolchain.toml');

/** The `key = value` entries of the `[table]` section, comments removed. */
function tableEntries(text: string, table: string): Map<string, string> {
  const lines = text.split(/\r?\n/);
  const start = lines.findIndex((line) => line.trim() === `[${table}]`);
  const entries = new Map<string, string>();
  if (start < 0) {
    return entries;
  }
  for (const line of lines.slice(start + 1)) {
    const entry = line.replace(/#.*$/, '').trim();
    if (entry === '') {
      continue;
    }
    if (entry.startsWith('[')) {
      break;
    }
    const separator = entry.indexOf('=');
    if (separator < 0) {
      continue;
    }
    const key = entry.slice(0, separator).trim();
    const value = entry
      .slice(separator + 1)
      .trim()
      .replace(/\s+/g, ' ');
    entries.set(key, value);
  }
  return entries;
}

describe('rust-core: Rust version equals the pinned toolchain', () => {
  it('sets rust-version in [workspace.package] to the quoted channel of [toolchain]', async () => {
    const cargo = await fs.readFile(cargoPath, 'utf8');
    const toolchain = await fs.readFile(toolchainPath, 'utf8');
    const channel = tableEntries(toolchain, 'toolchain').get('channel');

    assert.equal(channel, '"1.99.1"', '[toolchain] must set channel to "1.99.1"');
    assert.equal(
      tableEntries(cargo, 'workspace.package').get('rust-version'),
      channel,
      '[workspace.package] rust-version must equal the channel of [toolchain]',
    );
  });
});

/** The text with every line's `#` comment removed. */
function withoutComments(text: string): string {
  return text
    .split(/\r?\n/)
    .map((line) => line.replace(/#.*$/, ''))
    .join('\n');
}

/** The quoted member paths of the `[workspace]` table. */
function workspaceMembers(text: string): string[] {
  const section = withoutComments(text).match(/\[workspace\]([\s\S]*?)(?=\n\[|$)/)?.[1] ?? '';
  const list = section.match(/\bmembers\s*=\s*\[([\s\S]*?)\]/)?.[1] ?? '';
  return [...list.matchAll(/"([^"]+)"/g)].map((match) => match[1] ?? '');
}

/** The `[workspace.dependencies]` keys whose value holds no `path`. */
function pathlessDependencies(text: string): string[] {
  return [...tableEntries(text, 'workspace.dependencies')]
    .filter(([, value]) => !/\bpath\s*=/.test(value))
    .map(([key]) => key);
}

/** Whether `name` starts a line of a manifest with comments removed. */
function namesDependency(manifest: string, name: string): boolean {
  const escaped = name.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
  return new RegExp(`^${escaped}(?:\\.|\\s*=)`, 'm').test(withoutComments(manifest));
}

/** The table headers of a manifest that another header or the end of the file follows. */
function emptyTables(text: string): string[] {
  const lines = withoutComments(text)
    .split(/\r?\n/)
    .map((line) => line.trim())
    .filter((line) => line !== '');
  const empty: string[] = [];
  for (let index = 0; index < lines.length; index += 1) {
    const header = lines[index] ?? '';
    const next = lines[index + 1];
    if (header.startsWith('[') && (next === undefined || next.startsWith('['))) {
      empty.push(header);
    }
  }
  return empty;
}

describe('rust-core: Dev profile keeps line tables only', () => {
  it('sets debug to "line-tables-only" in [profile.dev]', async () => {
    const cargo = await fs.readFile(cargoPath, 'utf8');

    assert.equal(
      tableEntries(cargo, 'profile.dev').get('debug'),
      '"line-tables-only"',
      '[profile.dev] must set debug to "line-tables-only"',
    );
  });
});

describe('rust-core: No unused workspace settings', () => {
  it('names every [workspace.dependencies] entry without a path in a member manifest', async () => {
    const cargo = await fs.readFile(cargoPath, 'utf8');
    const members = workspaceMembers(cargo);
    assert.ok(members.length > 0, '[workspace] must list members');
    const manifests = await Promise.all(
      members.map(async (member) => ({
        member,
        text: await fs.readFile(path.join(repoRoot, member, 'Cargo.toml'), 'utf8'),
      })),
    );

    const unused = pathlessDependencies(cargo).filter(
      (name) => !manifests.some(({ text }) => namesDependency(text, name)),
    );
    assert.deepEqual(unused, [], 'every pathless workspace dependency must be named by a member');
    assert.equal(
      pathlessDependencies(cargo).includes('insta'),
      false,
      'insta must not be a pathless workspace dependency no member names',
    );
  });

  it('leaves no member manifest with a table header followed by another or the end', async () => {
    const cargo = await fs.readFile(cargoPath, 'utf8');
    for (const member of workspaceMembers(cargo)) {
      const manifest = await fs.readFile(path.join(repoRoot, member, 'Cargo.toml'), 'utf8');

      assert.deepEqual(
        emptyTables(manifest),
        [],
        `${member}/Cargo.toml must not hold a table without an entry`,
      );
    }
  });
});
