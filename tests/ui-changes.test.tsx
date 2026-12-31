import assert from 'node:assert/strict';
import { scenario } from '@matteeh/osq/testing';
import { renderToStaticMarkup } from 'react-dom/server';
import { App } from '../packages/ui/src/app.js';
import {
  type ChangeFilter,
  changeSummary,
  filterChanges,
} from '../packages/ui/src/changes/index.js';
import type { WebChangeNode, WebMetricObservation } from '../src/core/web/web-data-types.js';

function observation(overrides: Partial<WebMetricObservation> = {}): WebMetricObservation {
  return {
    cost: null,
    costCoverage: { reported: 0, total: 0 },
    tokens: [],
    durations: [],
    firstAttemptPass: { reported: 0, total: 0 },
    ...overrides,
  };
}

function changeNode(
  overrides: Partial<WebChangeNode> & Pick<WebChangeNode, 'folderKey' | 'title'>,
): WebChangeNode {
  return {
    kind: 'change',
    id: null,
    slug: overrides.folderKey,
    state: 'archived',
    created: null,
    approved: null,
    landed: null,
    rejection: null,
    planner: null,
    taskCount: 1,
    attempts: 0,
    execution: observation(),
    planning: observation(),
    ...overrides,
  };
}

const step = (state: NonNullable<WebChangeNode['nextStep']>['state'], detail?: string) => ({
  state,
  command: null,
  detail: detail ?? null,
});

const active = (state: Parameters<typeof step>[0], detail?: string) =>
  ({ state: 'active', taskCount: 4, doneCount: 2, nextStep: step(state, detail) }) as const;

const NOW = Date.parse('2026-12-31T12:00:00.000Z');

/** One node for each `change` cell of the "Rows in words" table. */
const NODES: Readonly<Record<string, Partial<WebChangeNode>>> = {
  'active, `unplanned`': active('unplanned'),
  'active, `ready-for-approval`': active('ready-for-approval'),
  'active, `planning`': active('planning'),
  'active, `running`': active('running'),
  'active, `blocked`, detail `waiting for 421`': active('blocked', 'waiting for 421'),
  'active, `dead`': active('dead'),
  'active, `dead`, `autoSteer` `ready`': {
    ...active('dead', 'revised plan ready'),
    autoSteer: { outcome: 'ready', changed: [] },
  },
  'archived, `archived`, detail `not landed`': {
    ...active('archived', 'not landed'),
    state: 'archived',
    doneCount: 4,
    landed: '2026-12-28T20:00:00.000Z',
  },
  'archived, null': {
    state: 'archived',
    taskCount: 1,
    doneCount: 1,
    nextStep: null,
    landed: '2026-12-20T20:00:00.000Z',
    planning: observation({ costCoverage: { reported: 0, total: 1 } }),
    execution: observation({ cost: 1.25, costCoverage: { reported: 1, total: 2 } }),
  },
  'archived, null, planned for $0.05 and built for $1.25': {
    state: 'archived',
    doneCount: 1,
    nextStep: null,
    landed: '2026-12-31T09:07:00.000Z',
    planning: observation({ cost: 0.05, costCoverage: { reported: 1, total: 1 } }),
    execution: observation({ cost: 1.25, costCoverage: { reported: 1, total: 1 } }),
  },
  'archived, null, built with no cost reported': {
    state: 'archived',
    doneCount: 1,
    nextStep: null,
    landed: '2026-12-30T09:07:00.000Z',
    execution: observation({ costCoverage: { reported: 0, total: 1 } }),
  },
  'rejected, null, reason `Not needed`': {
    state: 'rejected',
    taskCount: 3,
    nextStep: null,
    rejection: { reason: 'Not needed', timestamp: '2026-12-01T00:00:00.000Z' },
  },
};

const plain = (cell: string): string => cell.replaceAll('`', '');

scenario('web-inspection', 'Rows in words', { covers: changeSummary }, async ({ run, each }) => {
  await each('it has the status, tone, live dot and note below:', (row) => {
    const overrides = NODES[row.change];
    assert.ok(overrides, row.change);
    const summary = run(
      changeNode({ folderKey: '005-demo', title: 'Demo', id: 5, ...overrides }),
      NOW,
      'UTC',
    );
    assert.deepEqual(
      [summary.status, summary.tone, summary.live ? 'yes' : 'no', summary.note],
      [plain(row.status), plain(row.tone), row.live, plain(row.note)],
    );
  });
});

scenario(
  'web-inspection',
  'Task steps in a row',
  { covers: changeSummary },
  async ({ run, then }) => {
    const taskStates = ['done', 'running', 'dead', 'regressed', 'pending'] as const;
    const base = { folderKey: '005-demo', title: 'Demo', id: 5, taskStates };
    const open = run(changeNode({ ...base, state: 'active', nextStep: step('running') }));
    const landed = run(changeNode({ ...base, nextStep: null }));
    await then('its steps are done, running, failed, failed and waiting', () =>
      assert.deepEqual(open.steps, ['done', 'running', 'failed', 'failed', 'waiting']),
    );
    await then('the same change has no steps once it has landed', () =>
      assert.deepEqual(landed.steps, []),
    );
  },
);

const LIST: readonly WebChangeNode[] = [
  changeNode({ folderKey: '002-rejected', title: 'Two', id: 2, state: 'rejected' }),
  changeNode({ folderKey: '003-landed', title: 'Three', id: 3 }),
  changeNode({ folderKey: '005-running', title: 'Five', id: 5, ...active('running') }),
  changeNode({
    folderKey: '006-to-land',
    title: 'Six',
    id: 6,
    nextStep: step('archived', 'not landed'),
  }),
  changeNode({ folderKey: '008-landed', title: 'Eight', id: 8 }),
];

scenario(
  'web-inspection',
  'Filtering the list',
  { covers: filterChanges },
  async ({ run, each }) => {
    await each('it shows these, in this order:', (row) =>
      assert.equal(
        run(LIST, plain(row.filter) as ChangeFilter)
          .map((node) => node.id)
          .join(', '),
        row.changes,
      ),
    );
  },
);

/** The changes route as the app draws it when it opens. */
const openApp = (): string =>
  renderToStaticMarkup(
    <App
      route={{ name: 'changes' }}
      documents={{
        report: null,
        graph: { capabilities: [], changes: LIST, edges: [] },
        inbox: null,
        change: null,
      }}
      loading={false}
      error={null}
      onNavigate={() => {}}
      onRefresh={() => {}}
    />,
  );

scenario(
  'web-inspection',
  'Opening the changes list',
  { covers: openApp },
  async ({ run, then }) => {
    const html = run();
    await then('`Open` is picked, and the list says `2 changes`', () => {
      assert.match(html, /checked=""[^>]*\/>Open</);
      assert.match(html, />2 changes</);
    });
    await then('it draws one link for 6 and one for 5, and nothing else', () =>
      assert.deepEqual(
        [...html.matchAll(/<a href="(#\/changes\/[^"]+)"/g)].map((match) => match[1]),
        ['#/changes/006-to-land', '#/changes/005-running'],
      ),
    );
  },
);
