import assert from 'node:assert/strict';
import { describe, it } from 'node:test';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { App, type AppProps } from '../packages/ui/src/app.js';
import { HomeView, needsYouKindLabel } from '../packages/ui/src/home/index.js';
import type { Inbox } from '../src/core/status/inbox.js';

const CHANGE = { id: '010', title: 'Active Change' };

function emptyInbox(): Inbox {
  return { needsYou: [], running: [], landed: [] };
}

function render(inbox: Inbox): string {
  return renderToStaticMarkup(createElement(HomeView, { inbox }));
}

function renderApp(inbox: Inbox): string {
  const props: AppProps = {
    route: { name: 'home' },
    documents: { report: null, graph: null, inbox, change: null },
    loading: false,
    error: null,
    onNavigate: () => {},
    onRefresh: () => {},
  };
  return renderToStaticMarkup(createElement(App, props));
}

function count(html: string, pattern: RegExp): number {
  return (html.match(pattern) ?? []).length;
}

describe('home view', () => {
  it('shows every needs-you kind in words with what to do and its change link', () => {
    const inbox: Inbox = {
      ...emptyInbox(),
      needsYou: [
        { kind: 'approval', change: CHANGE, task: null, command: 'osq approve 010' },
        {
          kind: 'task-dead',
          change: CHANGE,
          task: { number: '2', title: 'Running task' },
          command: 'osq retry 010 2',
        },
        {
          kind: 'task-regressed',
          change: CHANGE,
          task: { number: '3', title: 'Regressed task' },
          command: 'osq retry 010 3',
        },
        {
          kind: 'change-regressed',
          change: CHANGE,
          task: null,
          command: 'osq reject 010 --reason <text>',
        },
      ],
    };

    const html = render(inbox);
    assert.match(html, /Waiting for you[\s\S]*Read the plan, then approve it\./);
    assert.match(html, /Halted[\s\S]*Task 2, Running task, stopped\./);
    assert.match(html, /Task 3, Regressed task, passed before and fails now\./);
    assert.match(html, /Its tasks passed, but the whole change fails\./);
    assert.doesNotMatch(html, /osq (?:approve|retry|reject)/);
    assert.match(html, /<b>Active Change<\/b>/);
    assert.equal(count(html, /href="#\/changes\/010"/g), 4);
  });

  it('shows running task identity and server-derived elapsed time', () => {
    const inbox: Inbox = {
      ...emptyInbox(),
      running: [
        {
          change: CHANGE,
          task: { number: '2', title: 'Running task' },
          pid: 1234,
          startedAt: '2026-06-01T00:00:00.000Z',
          elapsedSeconds: 42,
          command: 'osq show 010',
        },
      ],
    };

    const html = render(inbox);
    assert.match(html, /Running/);
    assert.match(html, /Task 2: Running task · for 42 sec/);
    assert.match(html, /href="#\/changes\/010"/);
  });

  it('labels landed items as since the last look and shows the archive time', () => {
    const inbox: Inbox = {
      ...emptyInbox(),
      landed: [
        {
          change: { id: '002', title: 'Archived Change' },
          archivedAt: '2026-02-01T00:00:00.000Z',
          command: 'osq show 002',
        },
      ],
    };

    const html = render(inbox);
    assert.match(html, /Landed since last look/);
    assert.match(html, /Finished \d+ (?:Jan|Feb)(?: 2026)? \d\d:\d\d/);
    assert.match(html, /href="#\/changes\/002"/);
  });

  it('shows one empty-state line per group and no error for a quiet repository', () => {
    const html = renderApp(emptyInbox());
    assert.match(html, /Needs you/);
    assert.match(html, /Nothing needs you\./);
    assert.match(html, /Running/);
    assert.match(html, /Nothing is running\./);
    assert.match(html, /Landed since last look/);
    assert.match(html, /Nothing landed since your last look\./);
    assert.doesNotMatch(html, /role="alert"/);
    assert.doesNotMatch(html, /state-error/);
  });

  it('maps every needs-you kind to its words', () => {
    assert.equal(needsYouKindLabel('approval'), 'Waiting for you');
    assert.equal(needsYouKindLabel('task-dead'), 'Halted');
    assert.equal(needsYouKindLabel('task-regressed'), 'Halted');
    assert.equal(needsYouKindLabel('change-regressed'), 'Halted');
  });
});
