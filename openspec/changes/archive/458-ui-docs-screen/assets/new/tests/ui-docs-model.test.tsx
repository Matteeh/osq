import assert from 'node:assert/strict';
import { after } from 'node:test';
import { scenario } from '@matteeh/osq/testing';
import { findDocs, findRules } from '../packages/ui/src/docs/docs-model.js';
import { cleanupDocsProjects } from './docs-support.js';
import { fixtureSite } from './ui-docs-support.js';

after(cleanupDocsProjects);

const list = (names: readonly string[]): string => names.join(', ') || 'none';

scenario(
  'web-inspection',
  'Finding in the docs',
  { covers: findDocs },
  async ({ run, then, each }) => {
    const site = await fixtureSite();
    await each('each finds this:', (row) => {
      const found = run(site, row.words);
      assert.equal(
        list(found.groups.flatMap((group) => group.capabilities.map((page) => page.name))),
        row.capabilities,
      );
      assert.equal(list(found.rules.map((rule) => rule.name)), row.requirements);
      assert.equal(list(found.decisions.map((page) => page.number)), row.decisions);
      assert.equal(list(found.replaced.map((page) => page.number)), row.replaced);
    });
    await then('a group with nothing found in it is left out', () =>
      assert.deepEqual(
        run(site, 'tier').groups.map((group) => group.name),
        ['billing'],
      ),
    );
    await then(
      'on the page of `pricing`, `CODE` finds `Percentage codes` and `Code ownership`',
      () => {
        const pricing = site.capabilities.find((page) => page.name === 'pricing');
        assert.ok(pricing);
        assert.deepEqual(
          findRules(pricing, 'CODE').map((rule) => rule.name),
          ['Percentage codes', 'Code ownership'],
        );
      },
    );
  },
);
