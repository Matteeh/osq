import assert from 'node:assert/strict';
import fs from 'node:fs/promises';
import path from 'node:path';
import { describe, it } from 'node:test';
import { fileURLToPath } from 'node:url';
import { parse } from 'yaml';

const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');

/** Read one file under the repository root and parse it as YAML or JSON. */
async function readYaml(relative: string): Promise<Record<string, unknown>> {
  const text = await fs.readFile(path.join(repoRoot, relative), 'utf8');
  const value: unknown = parse(text);
  assert.ok(typeof value === 'object' && value !== null, `${relative} must parse as a mapping`);
  return value as Record<string, unknown>;
}

describe('rust-core: Two pinned versions', () => {
  it('pins OpenSpec 2.4.2 for the Rust parity package beside the root 1.13.1', async () => {
    const parity = await readYaml('packages/openspec-parity/package.json');
    assert.equal(parity.name, '@osq/openspec-parity');
    assert.equal(parity.version, '0.0.0');
    assert.equal(parity.private, true);
    assert.match(String(parity.description), /pins.*openspec.*rust parity.*adr 026/i);

    const dependencyFields = [
      'dependencies',
      'devDependencies',
      'peerDependencies',
      'optionalDependencies',
      'bundledDependencies',
      'bundleDependencies',
    ];
    const dependencies: [string, string][] = [];
    for (const field of dependencyFields) {
      const table = parity[field];
      if (table === undefined) continue;
      assert.ok(typeof table === 'object' && table !== null, `${field} must be a mapping`);
      for (const [name, version] of Object.entries(table)) {
        dependencies.push([name, String(version)]);
      }
    }
    assert.deepEqual(dependencies, [['@fission-ai/openspec', '2.4.2']]);

    const workspace = await readYaml('pnpm-workspace.yaml');
    const packages = workspace.packages;
    assert.ok(Array.isArray(packages), 'pnpm-workspace.yaml must list packages');
    const parityIndex = packages.indexOf('packages/openspec-parity');
    const uiIndex = packages.indexOf('packages/ui');
    assert.ok(parityIndex >= 0, 'pnpm-workspace.yaml must list packages/openspec-parity');
    assert.ok(uiIndex >= 0, 'pnpm-workspace.yaml must list packages/ui');
    assert.ok(parityIndex < uiIndex, 'packages/openspec-parity must come before packages/ui');

    const lock = await readYaml('pnpm-lock.yaml');
    const importers = lock.importers as Record<string, Record<string, unknown>>;
    const importer = importers['packages/openspec-parity'];
    assert.ok(importer !== undefined, 'pnpm-lock.yaml must hold the openspec-parity importer');
    const locked = (
      importer.devDependencies as
        | Record<string, { specifier?: string; version?: string }>
        | undefined
    )?.['@fission-ai/openspec'];
    assert.ok(locked !== undefined, 'the importer must depend on @fission-ai/openspec');
    assert.equal(locked.specifier, '2.4.2');
    assert.equal(String(locked.version).split('(')[0], '2.4.2');

    const root = await readYaml('package.json');
    const rootDev = root.devDependencies as Record<string, string> | undefined;
    assert.equal(rootDev?.['@fission-ai/openspec'], '1.13.1');
  });
});
