import assert from 'node:assert/strict';
import { describe, it } from 'node:test';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { HomeView } from '../packages/ui/src/home/index.js';
import { needsYouKindLabel } from '../packages/ui/src/home/labels.js';
import { needsYouRow } from '../packages/ui/src/home/rows-model.js';
import type { Inbox } from '../src/core/status/inbox.js';

type NeedsYouItem = Inbox['needsYou'][number];

interface StopRow {
  readonly label: string;
  readonly item: NeedsYouItem;
  readonly links: boolean;
  readonly title: string;
  readonly reason: string;
}

function stopItem(
  change: { id: string; title: string },
  autopilotStopped: NonNullable<NeedsYouItem['autopilotStopped']>,
  command: string,
): NeedsYouItem {
  return { kind: 'autopilot-stopped', change, task: null, command, autopilotStopped };
}

function render(items: readonly NeedsYouItem[]): string {
  return renderToStaticMarkup(
    createElement(HomeView, { inbox: { needsYou: [...items], running: [], landed: [] } }),
  );
}

describe('web-inspection: Autopilot stopped label', () => {
  it('reads the autopilot-stopped kind as Autopilot stopped', () => {
    assert.equal(needsYouKindLabel('autopilot-stopped'), 'Autopilot stopped');
  });
});

describe('web-inspection: Stop rows on the home view', () => {
  const rows: readonly StopRow[] = [
    {
      label: 'a stop that names its change',
      item: stopItem(
        { id: '003', title: 'Orders' },
        { reason: 'halted', item: 'orders', change: '003', detail: null },
        'osq plan 003',
      ),
      links: true,
      title: '<b>Orders</b>',
      reason: 'The change halted.',
    },
    {
      label: 'a stop before its item has a change',
      item: stopItem(
        { id: 'orders', title: 'Orders are totalled' },
        { reason: 'not_approved', item: 'orders', change: null, detail: null },
        'osq queue approve',
      ),
      links: false,
      title: '<b>Orders are totalled</b>',
      reason: 'You have not approved the queue. Run osq queue approve',
    },
  ];

  it('links the title only when the stop names a change and shows the reason', () => {
    for (const row of rows) {
      const html = render([row.item]);
      const titleAt = html.indexOf(row.title);
      const reasonAt = html.indexOf(row.reason);
      assert.ok(titleAt >= 0, `${row.label}: the row shows its title`);
      assert.ok(reasonAt > titleAt, `${row.label}: the reason reads after the title`);
      assert.match(html, /Autopilot stopped/, row.label);
      if (row.links) {
        assert.match(html, /href="#\/changes\/003"/, row.label);
      } else {
        assert.doesNotMatch(html, /href=/, row.label);
      }
    }
  });
});

describe('web-inspection: the needs-you model decides the route and the reason', () => {
  const approval: NeedsYouItem = {
    kind: 'approval',
    change: { id: '010', title: 'Active Change' },
    task: null,
    command: 'osq approve 010',
  };
  const taskDead: NeedsYouItem = {
    kind: 'task-dead',
    change: { id: '010', title: 'Active Change' },
    task: { number: '2', title: 'Running task' },
    command: 'osq retry 010 2',
  };
  const stopWithChange = stopItem(
    { id: '003', title: 'Orders' },
    { reason: 'halted', item: 'orders', change: '003', detail: 'task 1 dead' },
    'osq plan 003',
  );
  const stopBeforeChange = stopItem(
    { id: 'orders', title: 'Orders are totalled' },
    { reason: 'not_approved', item: 'orders', change: null, detail: null },
    'osq queue approve',
  );

  const rows: readonly {
    readonly item: NeedsYouItem;
    readonly route: string | null;
    readonly reason: string;
  }[] = [
    { item: approval, route: '#/changes/010', reason: 'Read the plan, then approve it.' },
    { item: taskDead, route: '#/changes/010', reason: 'Task 2, Running task, stopped.' },
    { item: stopWithChange, route: '#/changes/003', reason: 'The change halted.' },
    {
      item: stopBeforeChange,
      route: null,
      reason: 'You have not approved the queue. Run osq queue approve',
    },
  ];

  it('returns the route and reason of each case', () => {
    for (const row of rows) {
      const { href, change } = needsYouRow(row.item);
      assert.equal(href, row.route, row.item.kind);
      assert.equal(change.note, row.reason, row.item.kind);
    }
  });
});
