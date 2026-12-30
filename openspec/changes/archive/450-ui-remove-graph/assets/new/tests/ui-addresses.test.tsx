import assert from 'node:assert/strict';
import { scenario } from '@matteeh/osq/testing';
import { resolveRoute } from '../packages/ui/src/router.js';

const plain = (cell: string): string => cell.replaceAll('`', '');

scenario(
  'web-inspection',
  'Address of each view',
  { covers: resolveRoute },
  async ({ run, each }) => {
    await each('this view opens:', (row) => {
      const address = row.address === 'none' ? '' : plain(row.address);
      assert.equal(run(address).name, plain(row.view));
    });
  },
);
