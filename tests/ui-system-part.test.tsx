import assert from 'node:assert/strict';
import { scenario } from '@matteeh/osq/testing';
import { renderToStaticMarkup } from 'react-dom/server';
import type { DocsSite, LinksDocument, WebGraph } from '../packages/ui/src/contracts.js';
import { createDashboardData } from '../packages/ui/src/data.js';
import { type Route, parseHash, routeToHash } from '../packages/ui/src/router.js';
import { PartView, partFacts, partUses } from '../packages/ui/src/system/index.js';
import { graphOf, made } from './ui-report-support.js';

type Capability = DocsSite['capabilities'][number];

const plain = (cell: string): string => cell.replaceAll('`', '');
const words = (html: string): string => html.replace(/<[^>]*>/g, ' ').replace(/\s+/g, ' ');

const entry = (requirement: string, scenarioName: string, tests: string[]) => ({
  requirement,
  scenario: scenarioName,
  functions: [],
  tests,
});

const part = (name: string, more: Partial<Capability> = {}): Capability =>
  ({
    name,
    purpose: `What ${name} is for.`,
    group: 'shop',
    requirements: [{ name: 'One' }, { name: 'Two' }],
    codeMap: null,
    ...more,
  }) as Capability;

const PRICING = part('pricing', {
  codeMap: [
    entry('Code ownership', 'Who owns it', []),
    entry('Rounding', 'Half up', ['tests/a.rs']),
    entry('Rounding', 'Below zero', []),
  ],
});

const SITE = { capabilities: [PRICING, part('mail')], adrs: [], groups: [] } as unknown as DocsSite;

const LINKS: LinksDocument = {
  parts: [
    { name: 'app', uses: ['shop'] },
    { name: 'cents', uses: [] },
    { name: 'pricing', uses: ['cents'] },
    { name: 'shop', uses: ['pricing', 'web'] },
    { name: 'web', uses: ['pricing', 'shop'] },
  ],
};

scenario(
  'web-inspection',
  'What a change to a part could break',
  { covers: partUses },
  async (test) => {
    await test.each('each part has these lists and says:', (row) => {
      const uses = test.run(LINKS, row.part);
      const list = (cell: string) => (cell === 'none' ? [] : cell.split(', '));
      assert.deepEqual(uses?.usedBy, list(row['used by']));
      assert.deepEqual(uses?.through, list(row['through them']));
      assert.deepEqual(uses?.uses, list(row.uses));
      assert.equal(uses?.summary, plain(row.says));
    });
    await test.then('a part the links lack gives nothing', () =>
      assert.equal(test.run(LINKS, 'mail'), null),
    );
  },
);

const running = {
  ...made({ id: 7, landed: null, state: 'active', pass: [0, 2] }),
  nextStep: { state: 'running', command: null, detail: null },
  taskCount: 2,
  doneCount: 1,
  planning: { cost: null, costCoverage: { reported: 0, total: 0 } },
};

const GRAPH: WebGraph = graphOf(
  [
    made({ id: 5, landed: '2026-12-01T10:00:00.000Z', pass: [8, 10] }),
    made({ id: 6, landed: '2026-12-02T10:00:00.000Z', pass: [1, 1] }),
    running as ReturnType<typeof made>,
  ],
  [
    ['5-change', 'pricing'],
    ['7-change', 'pricing'],
    ['6-change', 'mail'],
  ],
);

scenario('web-inspection', 'Numbers of a part', { covers: partFacts }, async (test) => {
  const facts = test.run(PRICING, GRAPH);
  const figures = (page: Capability, graph: WebGraph) =>
    test.run(page, graph).figures.map(({ value, note }) => [value, note]);
  await test.then(
    'it has 2 requirements, 1 finished change, 2 of 10 tasks tried again and 1 of 2 scenarios without a test',
    () =>
      assert.deepEqual(figures(PRICING, GRAPH), [
        ['2', undefined],
        ['1', undefined],
        ['2', 'of 10 tasks'],
        ['1', 'of 2 scenarios'],
      ]),
  );
  await test.then('change 7 is the only work going on', () =>
    assert.deepEqual(
      facts.open.map(({ id }) => id),
      ['7-change'],
    ),
  );
  await test.then('the gap is `Below zero` of `Rounding`', () =>
    assert.deepEqual(facts.gaps, [{ requirement: 'Rounding', scenario: 'Below zero' }]),
  );
  await test.then(
    'a part without changes says `None yet`, and one whose code is not linked `Not known`',
    () =>
      assert.deepEqual(figures(part('mail'), graphOf([])).slice(1), [
        ['0', undefined],
        ['None yet', undefined],
        ['Not known', 'Its code is not linked'],
      ]),
  );
});

const drawPart = (name: string, links?: LinksDocument | null): string =>
  renderToStaticMarkup(<PartView site={SITE} graph={GRAPH} links={links} name={name} />);

scenario('web-inspection', 'Page of a part', { covers: drawPart }, async (test) => {
  const html = test.run('pricing', LINKS);
  await test.then(
    'its headings are `pricing`, `Work going on here`, `What could break` and `Size and trouble`, in that order',
    () =>
      assert.deepEqual(
        [...html.matchAll(/<h[23][^>]*>(.*?)<\/h[23]>/g)].map(([, text]) => text),
        ['pricing', 'Work going on here', 'What could break', 'Size and trouble'],
      ),
  );
  await test.then(
    'it links to all parts, to its docs page, to change 7 and to the page of every part next to it',
    () => {
      for (const hash of [
        '#/system',
        '#/docs/capabilities/pricing',
        '#/changes/7-change',
        '#/system/shop',
        '#/system/web',
        '#/system/app',
        '#/system/cents',
      ]) {
        assert.ok(html.includes(`href="${hash}"`), hash);
      }
    },
  );
  await test.then(
    '`mail` has no work going on, and says osq reads uses from Rust crates only',
    () => {
      const mail = words(test.run('mail', LINKS));
      assert.doesNotMatch(mail, /Work going on here/);
      assert.match(mail, /It reads that from Rust crates only\./);
    },
  );
  await test.then(
    'before the links are there it says `On its way.`, and on a server without them that it cannot tell',
    () => {
      assert.match(words(test.run('pricing')), /On its way\./);
      assert.match(words(test.run('pricing', null)), /This server cannot tell/);
    },
  );
  await test.then('a part `missing` says `No such part.` and links back to all parts', () => {
    const missing = test.run('missing', LINKS);
    assert.match(missing, /No such part\./);
    assert.match(missing, /href="#\/system"/);
  });
});

scenario('web-inspection', 'Address of a part', { covers: parseHash }, async (test) => {
  await test.then(
    '`#/system/pricing` opens the part `pricing`, and gives that address back',
    () => {
      const route = test.run('#/system/pricing');
      assert.deepEqual(route, { name: 'system-part', part: 'pricing' });
      assert.equal(routeToHash(route as Route), '#/system/pricing');
    },
  );
  await test.then('`#/system/a%2Fb` opens nothing', () =>
    assert.equal(test.run('#/system/a%2Fb'), null),
  );
});

/** Load the page of a part from a server that answers these documents. */
async function loadPart(links: unknown) {
  const calls: string[] = [];
  const documents: Record<string, unknown> = {
    '/api/docs': { version: 1, groups: [], capabilities: [], adrs: [] },
    '/api/graph': { capabilities: [], changes: [], edges: [] },
    '/api/links': links,
  };
  const data = createDashboardData({
    inline: null,
    global: {},
    fetch: async (input) => {
      calls.push(input);
      const found = documents[input] !== undefined;
      return { ok: found, status: found ? 200 : 404, json: async () => documents[input] };
    },
  });
  const snapshot = await data.load({ name: 'system-part', part: 'pricing' });
  data.close();
  assert.ok(snapshot.docs && snapshot.graph, 'the docs and the graph are there');
  return { calls, links: snapshot.links };
}

scenario('web-inspection', 'Page of a part loads', { covers: loadPart }, async (test) => {
  const { calls, links } = await test.run(LINKS);
  await test.then('it asks for the docs and the graph, and then for the links', () => {
    assert.deepEqual(calls, ['/api/docs', '/api/graph', '/api/links']);
    assert.deepEqual(links, LINKS);
  });
  await test.then('a server without the links gives no error', async () => {
    assert.equal((await test.run(undefined)).links, null);
    assert.equal((await test.run({ parts: 'none' })).links, null);
  });
});
