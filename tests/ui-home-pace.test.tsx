import assert from 'node:assert/strict';
import { scenario } from '@matteeh/osq/testing';
import { renderToStaticMarkup } from 'react-dom/server';
import type { Inbox, StepsDocument, WebGraph } from '../packages/ui/src/contracts.js';
import { createDashboardData } from '../packages/ui/src/data.js';
import { HomeView, stepPaces } from '../packages/ui/src/home/index.js';

type StepsChange = StepsDocument['changes'][number];

const START = Date.parse('2026-12-01T10:00:00.000Z');
const at = (minutes: number): string => new Date(START + minutes * 60_000).toISOString();

const change = (id: number, more: Partial<StepsChange> = {}): StepsChange => ({
  change: `${id}-demo`,
  planned: null,
  approved: null,
  started: null,
  built: null,
  finished: null,
  landed: null,
  stops: [],
  ...more,
});

const stop = (reason: string) => ({ task: '1', reason, at: at(0) });

/** One change per wait: planned at zero and approved after that many minutes. */
const approvedAfter = (waits: readonly number[]): StepsDocument => ({
  changes: waits.map((wait, id) => change(id, { planned: at(0), approved: at(wait) })),
});

const DONE: StepsDocument = {
  changes: [1, 2, 3, 4, 5].map((id) =>
    change(id, {
      planned: at(0),
      approved: at(70),
      started: at(80),
      built: at(110),
      finished: at(113),
      landed: at(114),
      stops: id < 3 ? [stop('change_verify_red')] : [],
    }),
  ),
};

scenario('web-inspection', 'Usual time of a step', { covers: stepPaces }, async ({ run, each }) => {
  await each('the usual time of Approve is:', (row) => {
    const waits = row.minutes.split(', ').map(Number);
    const approve = run(approvedAfter(waits)).find((pace) => pace.id === 'approve');
    assert.equal(approve?.usual ?? 'not known', Number(row.usual) * 60 || row.usual);
  });
});

scenario('web-inspection', 'Stops of a step', { covers: stepPaces }, async ({ run, then }) => {
  const paces = run({
    changes: [
      change(1, { stops: [stop('change_verify_red'), stop('timeout')] }),
      change(2, { stops: [stop('change_verify_red'), stop('verify_red'), stop('blocked')] }),
    ],
  });
  await then('Check has 2 stops, Build has 3, and Approve and Land have none', () =>
    assert.deepEqual(
      paces.map(({ name, stops }) => [name, stops]),
      [
        ['Approve', 0],
        ['Build', 3],
        ['Check', 2],
        ['Land', 0],
      ],
    ),
  );
});

const INBOX: Inbox = { needsYou: [], running: [], landed: [] };
const GRAPH = { capabilities: [], edges: [], changes: [] } as unknown as WebGraph;

const drawHome = (steps: StepsDocument | null): string =>
  renderToStaticMarkup(
    <HomeView inbox={INBOX} graph={GRAPH} steps={steps} onNavigate={() => {}} />,
  );

scenario('web-inspection', 'Where it hurts', { covers: drawHome }, async ({ run, then }) => {
  const html = run(DONE);
  const stepOf = (name: string): string =>
    html.split('<li').find((part) => part.includes(`>${name}</h3>`)) ?? '';
  await then(
    'above the loop it says `The slowest step is Approve: usually 1 h 10 min. Work stops most in Check: 2 times.` and `From the last 5 finished changes`',
    () => {
      const above = html.slice(0, html.indexOf('<ol'));
      assert.ok(
        above.includes(
          'The slowest step is Approve: usually 1 h 10 min. Work stops most in Check: 2 times.',
        ),
      );
      assert.ok(above.includes('From the last 5 finished changes'));
    },
  );
  await then('Check says `Usually 3 min, stopped 2 times` and Land says `Usually 1 min`', () => {
    assert.ok(stepOf('Check').includes('>Usually 3 min, stopped 2 times<'));
    assert.ok(stepOf('Land').includes('>Usually 1 min<'));
  });
  await then('Idea and Plan say no time', () => {
    for (const name of ['Idea', 'Plan']) assert.doesNotMatch(stepOf(name), /osq-loop-pace/);
  });
  await then(
    'without the document, or with no finished change, the loop is drawn as before',
    () => {
      for (const steps of [null, { changes: [] }]) {
        const bare = run(steps);
        assert.match(bare, /<ol aria-label="The loop">/);
        assert.doesNotMatch(bare, /osq-loop-pace|home-hurts/);
      }
    },
  );
});

/** Load home from a server that answers only these documents. */
async function loadFrom(documents: Record<string, unknown>): Promise<StepsDocument | null> {
  const data = createDashboardData({
    inline: null,
    global: {},
    fetch: async (input) => ({
      ok: input in documents,
      status: input in documents ? 200 : 404,
      json: async () => documents[input],
    }),
  });
  const { steps, graph } = await data.load({ name: 'home' });
  data.close();
  assert.ok(graph, 'the graph is loaded');
  return steps ?? null;
}

scenario('web-inspection', 'Server without step times', { covers: loadFrom }, async (test) => {
  const both = { '/api/inbox': INBOX, '/api/graph': GRAPH };
  await test.then('home loads without an error and without step times', async () => {
    assert.equal(await test.run(both), null);
    assert.equal(await test.run({ ...both, '/api/steps': { changes: 'none' } }), null);
  });
  await test.then('a server that has them gives them to home', async () =>
    assert.deepEqual(await test.run({ ...both, '/api/steps': DONE }), DONE),
  );
});
