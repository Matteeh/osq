import assert from 'node:assert/strict';
import { scenario } from '@matteeh/osq/testing';
import { renderToStaticMarkup } from 'react-dom/server';
import type { Inbox, WebGraph } from '../packages/ui/src/contracts.js';
import { type DashboardSnapshot, createDashboardData } from '../packages/ui/src/data.js';
import { HomeView, loopStepOf, loopSteps } from '../packages/ui/src/home/index.js';
import type { WebChangeNode, WebMetricObservation } from '../src/core/web/web-data-types.js';

const NONE: WebMetricObservation = {
  cost: null,
  costCoverage: { reported: 0, total: 0 },
  tokens: [],
  durations: [],
  firstAttemptPass: { reported: 0, total: 0 },
};

type State = NonNullable<WebChangeNode['nextStep']>['state'];

function node(id: number, state: State | null, more: Partial<WebChangeNode> = {}): WebChangeNode {
  return {
    kind: 'change',
    id,
    folderKey: `${id}-demo`,
    slug: 'demo',
    title: `Change ${id}`,
    state: 'active',
    created: null,
    approved: null,
    landed: null,
    rejection: null,
    planner: null,
    taskCount: 2,
    doneCount: 1,
    attempts: 0,
    execution: NONE,
    planning: NONE,
    nextStep: state === null ? null : { state, command: null, detail: null },
    ...more,
  };
}

const plain = (cell: string): string => cell.replaceAll('`', '');

scenario('web-inspection', 'Step of a change', { covers: loopStepOf }, async ({ run, each }) => {
  await each('it is on this step:', (row) => {
    const next = plain(row['next step']);
    const place = plain(row.place) as WebChangeNode['state'];
    const autoSteer = next === 'dead, revised' ? { outcome: 'ready', changed: [] } : null;
    const state = next === 'none' ? null : (next.split(',')[0] as State);
    const doneCount = Number(row['tasks done'].split(' ')[0]);
    const step = run(node(5, state, { state: place, doneCount, autoSteer } as object));
    assert.equal(step ?? 'none', row.step.toLowerCase());
  });
});

scenario('web-inspection', 'Order on a step', { covers: loopSteps }, async ({ run, then }) => {
  const steps = run([
    node(4, 'running'),
    node(3, 'blocked', {
      nextStep: { state: 'blocked', command: null, detail: 'waiting for 4' },
    }),
    node(6, 'dead'),
    node(5, 'dead'),
  ]);
  const build = steps.find((step) => step.id === 'build');
  await then('Build holds 5, 6, 3 and 4 in that order', () =>
    assert.deepEqual(
      build?.changes.map((change) => change.number),
      ['5', '6', '3', '4'],
    ),
  );
  await then(
    'they say `Halted`, `Halted`, `Blocked · waiting for 4` and `Running · 1 of 2 tasks done`',
    () =>
      assert.deepEqual(
        build?.changes.map((change) => change.status),
        ['Halted', 'Halted', 'Blocked · waiting for 4', 'Running · 1 of 2 tasks done'],
      ),
  );
  await then('only 5 and 6 are marked as waiting for a person', () =>
    assert.deepEqual(
      build?.changes.map((change) => change.waits),
      [true, true, false, false],
    ),
  );
});

scenario('web-inspection', 'Crowded step', { covers: loopSteps }, async ({ run, then }) => {
  const landing = (count: number) =>
    run(
      Array.from({ length: count }, (_, i) => node(i + 1, 'archived', { state: 'archived' })),
    ).find((step) => step.id === 'land')?.crowded;
  const three = landing(3);
  const four = landing(4);
  await then('with three it is not crowded', () => assert.equal(three, undefined));
  await then('with four it says `Crowded: 4 wait for you`', () =>
    assert.equal(four, 'Crowded: 4 wait for you'),
  );
});

const INBOX: Inbox = {
  needsYou: [
    {
      kind: 'approval',
      change: { id: '5', title: 'Change 5' },
      task: null,
      command: 'osq approve 5',
    },
  ],
  running: [],
  landed: [],
};
const GRAPH = {
  capabilities: [],
  edges: [],
  changes: [node(5, 'ready-for-approval')],
} as unknown as WebGraph;

function drawHome(graph: WebGraph | null): string {
  return renderToStaticMarkup(<HomeView inbox={INBOX} graph={graph} onNavigate={() => {}} />);
}

scenario('web-inspection', 'Home in order', { covers: drawHome }, async ({ run, then }) => {
  const html = run(GRAPH);
  await then(
    'the headings are Needs you, Where every change is, Running and Landed since last look, in that order',
    () =>
      assert.deepEqual(
        [...html.matchAll(/<h2[^>]*>([^<]+)<\/h2>/g)].map(([, text]) => text),
        ['Needs you', 'Where every change is', 'Running', 'Landed since last look'],
      ),
  );
  await then('the change is a link on the Approve step', () => {
    const approve = html.split('<li').find((part) => part.includes('>Approve</h3>')) ?? '';
    assert.match(approve, /href="#\/changes\/5-demo"/);
  });
});

scenario('web-inspection', 'Home before the picture', { covers: drawHome }, async (test) => {
  const html = test.run(null);
  await test.then('the Needs you list is there and the picture says it is on its way', () => {
    assert.match(html, /<code>osq approve 5<\/code>/);
    assert.match(html, /The picture is on its way\./);
    assert.doesNotMatch(html, /osq-loop/);
  });
});

/** Load home with each document answered on demand; say what was drawn when. */
async function loadHome(): Promise<{ calls: string[]; drawn: DashboardSnapshot[] }> {
  const calls: string[] = [];
  const documents: Record<string, unknown> = { '/api/inbox': INBOX, '/api/graph': GRAPH };
  const data = createDashboardData({
    inline: null,
    global: {},
    fetch: async (input) => {
      calls.push(input);
      return { ok: true, status: 200, json: async () => documents[input] };
    },
  });
  const drawn: DashboardSnapshot[] = [];
  data.subscribe((snapshot) => drawn.push(snapshot));
  await data.load({ name: 'home' });
  data.close();
  return { calls, drawn };
}

scenario('web-inspection', 'Home loads its list first', { covers: loadHome }, async (test) => {
  const { calls, drawn } = await test.run();
  await test.then('it asks for the inbox, then the graph, then the step times and the setup', () =>
    assert.deepEqual(calls, ['/api/inbox', '/api/graph', '/api/steps', '/api/setup']),
  );
  await test.then(
    'the first update holds the inbox without a graph, and the ones after it both',
    () =>
      assert.deepEqual(
        drawn.map(({ inbox, graph }) => [inbox !== null, graph !== null]),
        [
          [true, false],
          [true, true],
          [true, true],
          [true, true],
        ],
      ),
  );
});
