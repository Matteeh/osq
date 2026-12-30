import assert from 'node:assert/strict';
import fs from 'node:fs/promises';
import os from 'node:os';
import path from 'node:path';
import { scenario } from '@matteeh/osq/testing';
import { DEFAULT_CONFIG } from '../src/core/foundation/config.js';
import { getWebGraph } from '../src/core/web/web-data.js';

async function write(root: string, relative: string, content: string): Promise<void> {
  const target = path.join(root, relative);
  await fs.mkdir(path.dirname(target), { recursive: true });
  await fs.writeFile(target, content, 'utf8');
}

const spec = (name: string): string =>
  `# ${name} Specification\n\n## Purpose\n\n${name} purpose.\n`;

scenario(
  'web-inspection',
  'Group of a capability node',
  { covers: getWebGraph },
  async ({ run, then }) => {
    const root = await fs.mkdtemp(path.join(os.tmpdir(), 'osq-web-capability-group-'));
    try {
      for (const name of ['pricing', 'orders', 'broken']) {
        await write(root, `openspec/specs/${name}/spec.md`, spec(name));
      }
      await write(root, 'openspec/specs/pricing/osq.yml', 'group: inventory\n');
      await write(root, 'openspec/specs/broken/osq.yml', 'group: 7\n');
      const { capabilities } = await run(root, DEFAULT_CONFIG);
      const groupOf = (id: string) => capabilities.find((node) => node.id === id)?.group;
      await then('`pricing` has the group `inventory`', () =>
        assert.equal(groupOf('pricing'), 'inventory'),
      );
      await then('`orders` and `broken` have the group null', () => {
        assert.equal(groupOf('orders'), null);
        assert.equal(groupOf('broken'), null);
      });
    } finally {
      await fs.rm(root, { recursive: true, force: true });
    }
  },
);
