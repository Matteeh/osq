import assert from 'node:assert/strict';
import { scenario } from '@matteeh/osq/testing';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import type { DocsSite, WebGraph } from '../packages/ui/src/contracts.js';
import { createDashboardData } from '../packages/ui/src/data.js';
import {
  type SystemPick,
  SystemView,
  systemGroups,
  systemMap,
} from '../packages/ui/src/system/index.js';
import { graphOf, made } from './ui-report-support.js';

type Capability = DocsSite['capabilities'][number];

const plain = (cell: string): string => cell.replaceAll('`', '');
const words = (html: string): string => html.replace(/<[^>]*>/g, ' ').replace(/\s+/g, ' ');
const pick = (layer: SystemPick['layer'], decision: string | null = null): SystemPick => ({
  layer,
  decision,
});

function capability(name: string, group: string, more: Partial<Capability> = {}): Capability {
  return { name, group, ownership: [], decisions: [], codeMap: null, ...more } as Capability;
}

function siteOf(capabilities: readonly Capability[]): DocsSite {
  const names = [...new Set(capabilities.map((page) => page.group))];
  return {
    version: 1,
    groups: names.map((name) => ({
      name,
      capabilities: capabilities.filter((page) => page.group === name).map((page) => page.name),
    })),
    capabilities,
    adrs: [
      { number: '020', title: 'Writing', rule: 'Pure models.', capabilities: ['pricing'] },
      { number: '021', title: 'Money', rule: 'Whole cents.', capabilities: [] },
    ],
  } as unknown as DocsSite;
}

/** The three parts most scenarios use. */
const SHOP = siteOf([
  capability('pricing', 'shop'),
  capability('billing', 'shop'),
  capability('mail', 'tools'),
]);

/** Nothing was spent yet. */
const NOTHING = { cost: null, costCoverage: { reported: 0, total: 0 } };

const running = { ...made({ id: 7, landed: null, state: 'active' }), ...step('running') };

function step(state: string): object {
  return {
    nextStep: { state, command: null, detail: null },
    taskCount: 2,
    doneCount: 1,
    planning: NOTHING,
  };
}

/** What the map says about each part, and how the part looks. */
const said = (map: ReturnType<typeof systemMap>) =>
  Object.fromEntries(
    map.groups.flatMap((group) => group.parts).map((part) => [part.id, [part.note, part.look]]),
  );

scenario('web-inspection', 'Parts by group', { covers: systemGroups }, async ({ run, then }) => {
  const rust = (size: number) =>
    Array.from({ length: size }, (_, index) =>
      capability(`rust-${index}`, 'rust', {
        ownership: [`crates/${index < 6 ? 'kernel' : 'features'}/part-${index}/**`],
      }),
    );
  const tools = capability('mail', 'tools');
  const headings = (size: number) =>
    run(siteOf([...rust(size), tools])).map(({ name, pages }) => [name, pages.length]);
  await then('nine parts stay under `rust`, and `tools` has its own heading', () =>
    assert.deepEqual(headings(9), [
      ['rust', 9],
      ['tools', 1],
    ]),
  );
  await then('ten are under `rust: crates/kernel` and `rust: crates/features`', () =>
    assert.deepEqual(headings(10), [
      ['rust: crates/kernel', 6],
      ['rust: crates/features', 4],
      ['tools', 1],
    ]),
  );
});

scenario(
  'web-inspection',
  'Happening now on the map',
  { covers: systemMap },
  async ({ run, then }) => {
    const graph = graphOf(
      [running, made({ id: 5, landed: '2026-06-01T10:00:00.000Z' })],
      [
        ['7-change', 'pricing'],
        ['5-change', 'billing'],
      ],
    );
    const map = run(SHOP, graph, pick('now'));
    await then('`pricing` is marked and holds change 7, and every other part says `Quiet`', () => {
      const [pricing] = map.groups[0]?.parts ?? [];
      assert.equal(pricing?.look, 'marked');
      assert.deepEqual(
        pricing?.changes.map((change) => change.number),
        ['7'],
      );
      const { billing, mail } = said(map);
      assert.deepEqual(
        [billing, mail],
        [
          ['Quiet', undefined],
          ['Quiet', undefined],
        ],
      );
    });
    await then('it says `Work is going on in 1 of 3 parts.`', () =>
      assert.equal(map.summary, 'Work is going on in 1 of 3 parts.'),
    );
  },
);

scenario(
  'web-inspection',
  'A decision on the map',
  { covers: systemMap },
  async ({ run, then }) => {
    const none = run(SHOP, graphOf([]), pick('decisions'));
    const picked = run(SHOP, graphOf([]), pick('decisions', '020'));
    await then('before one is picked, it asks for one and each part says how many it has', () => {
      assert.equal(none.summary, 'Pick a decision to see which parts it holds for.');
      assert.deepEqual(said(none).pricing, ['0 decisions', undefined]);
    });
    await then(
      '`pricing` is marked with `Holds here`, and the others are faded with `Not here`',
      () =>
        assert.deepEqual(said(picked), {
          pricing: ['Holds here', 'marked'],
          billing: ['Not here', 'faded'],
          mail: ['Not here', 'faded'],
        }),
    );
    await then('it says `It holds for 1 of 3 parts: Pure models.`', () =>
      assert.equal(picked.summary, 'It holds for 1 of 3 parts: Pure models.'),
    );
  },
);

/** Linked scenarios, each with this many tests, under one requirement. */
const linked = (requirement: string, ...tests: number[]) =>
  tests.map((size, index) => ({
    requirement,
    scenario: `${requirement} ${index}`,
    code: [],
    tests: Array.from({ length: size }, () => 'tests/some.test.ts'),
  }));

scenario('web-inspection', 'Gaps on the map', { covers: systemMap }, async ({ run, then }) => {
  const codeMap = (...entries: ReturnType<typeof linked>) =>
    ({ codeMap: entries }) as unknown as Partial<Capability>;
  const site = siteOf([
    capability(
      'pricing',
      'shop',
      codeMap(...linked('Price', 1, 0, 0), ...linked('Code ownership', 0)),
    ),
    capability('billing', 'shop', codeMap(...linked('Bill', 1, 2))),
    capability('mail', 'tools'),
  ]);
  const map = run(site, graphOf([]), pick('gaps'));
  await then(
    'the parts say `2 of 3 have no test`, `Every scenario has a test` and `Not linked to tests`',
    () =>
      assert.deepEqual(said(map), {
        pricing: ['2 of 3 have no test', 'marked'],
        billing: ['Every scenario has a test', undefined],
        mail: ['Not linked to tests', 'faded'],
      }),
  );
  await then(
    'it says that no test names 2 scenarios in 1 part, and that one may still cover them',
    () =>
      assert.equal(
        map.summary,
        'No test names 2 scenarios in 1 part. A test may still cover one without naming it.',
      ),
  );
  await then('without a gap it says `Every linked scenario has a test that names it.`', () =>
    assert.equal(
      run(SHOP, graphOf([]), pick('gaps')).summary,
      'Every linked scenario has a test that names it.',
    ),
  );
});

scenario(
  'web-inspection',
  'Trouble on the map',
  { covers: systemMap },
  async ({ run, each, then }) => {
    await each('a part whose finished changes had these tasks says:', (row) => {
      const [first, all] = plain(row['right first, all']).split(' of ').map(Number);
      const landed = '2026-06-01T10:00:00.000Z';
      const graph = graphOf(
        [made({ id: 5, landed, pass: [first ?? 0, all ?? 0] }), running],
        [
          ['5-change', 'pricing'],
          ['7-change', 'pricing'],
        ],
      );
      const [note, look] = said(run(SHOP, graph, pick('trouble'))).pricing ?? [];
      assert.deepEqual([note, look ?? 'plain'], [plain(row.says), row.look]);
    });
    await then('at most three parts are marked, the worst share first in the line above', () => {
      const names = ['a', 'b', 'c', 'd'];
      const landed = '2026-06-01T10:00:00.000Z';
      const graph = graphOf(
        names.map((_, index) => made({ id: index, landed, pass: [9 - index, 10] })),
        names.map((name, index) => [`${index}-change`, name]),
      );
      const map = run(
        siteOf(names.map((name) => capability(name, 'shop'))),
        graph,
        pick('trouble'),
      );
      assert.equal(map.summary, 'Tasks need another try most often in d, c, b.');
      assert.equal(said(map).a?.[1], undefined);
    });
  },
);

function draw(site: DocsSite, graph: WebGraph, picked: SystemPick): string {
  return renderToStaticMarkup(
    createElement(SystemView, { site, graph, pick: picked, onPick: () => {} }),
  );
}

scenario('web-inspection', 'System map drawn', { covers: draw }, async ({ run, then }) => {
  const now = run(SHOP, graphOf([running], [['7-change', 'pricing']]), pick('now'));
  await then('it offers `Now`, `Decisions`, `Gaps` and `Trouble`', () =>
    assert.match(words(now), /System Now Decisions Gaps Trouble/),
  );
  await then('each part is a link to its docs page, under the heading of its group', () => {
    assert.match(words(now), /shop pricing 7.* billing Quiet tools mail Quiet/);
    for (const { name } of SHOP.capabilities)
      assert.ok(now.includes(`href="#/docs/capabilities/${name}"`));
  });
  await then('only Decisions has a field to pick a decision', () => {
    assert.ok(!now.includes('<select'));
    const decisions = run(SHOP, graphOf([]), pick('decisions', '020'));
    assert.match(decisions, /<option selected="">020 Writing<\/option>/);
  });
});

/** Opens the map against a server that has these documents. */
async function open(documents: Record<string, unknown>) {
  const calls: string[] = [];
  const data = createDashboardData({
    fetch: async (input) => {
      calls.push(input);
      return { ok: true, status: 200, json: async () => documents[input] };
    },
  });
  const snapshot = await data.load({ name: 'system' });
  data.close();
  return { calls, snapshot };
}

scenario('web-inspection', 'System map loads', { covers: open }, async ({ run, then }) => {
  const graph = graphOf([]);
  const { calls, snapshot } = await run({ '/api/docs': SHOP, '/api/graph': graph });
  await then('it asks for the docs and the graph, and nothing else', () => {
    assert.deepEqual(calls, ['/api/docs', '/api/graph']);
    assert.deepEqual([snapshot.docs, snapshot.graph], [SHOP, graph]);
  });
});
