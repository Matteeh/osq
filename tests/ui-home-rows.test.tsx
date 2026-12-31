import assert from 'node:assert/strict';
import { scenario } from '@matteeh/osq/testing';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { ChangeRow } from '../packages/design/react/change.js';
import { ActionResult } from '../packages/ui/src/change/PageActions.js';
import { timeWords } from '../packages/ui/src/home/format.js';
import { needsYouKindLabel } from '../packages/ui/src/home/labels.js';
import { landedRow, runningRow } from '../packages/ui/src/home/rows-model.js';
import type { Inbox } from '../src/core/status/inbox.js';

/** The middle of a day, in the time zone the tests name. */
const NOW = Date.parse('2026-12-31T12:00:00.000Z');
const CHANGE = { id: '007', title: 'Pricing' };

type Verb = NonNullable<Parameters<typeof ActionResult>[0]['verb']>;

const cell = (value: unknown): string => String(value).replaceAll('`', '');

scenario(
  'web-inspection',
  'Times as people say them',
  { covers: timeWords },
  async ({ run, each }) => {
    await each('they read:', (row) => {
      assert.equal(run(cell(row.time), NOW, cell(row.zone)), cell(row.reads));
    });
  },
);

scenario(
  'web-inspection',
  'Kinds in words',
  { covers: needsYouKindLabel },
  async ({ run, each }) => {
    await each('it reads:', (row) => {
      assert.equal(run(cell(row.kind) as Parameters<typeof needsYouKindLabel>[0]), cell(row.reads));
    });
  },
);

scenario('web-inspection', 'Running on home', { covers: runningRow }, async ({ run, then }) => {
  const item: Inbox['running'][number] = {
    change: CHANGE,
    task: { number: '2', title: 'Prices' },
    pid: 1,
    startedAt: '2026-12-31T11:59:18.000Z',
    elapsedSeconds: 42,
    command: 'osq show 007',
  };
  const { change, href } = run(item, NOW, 'UTC');
  await then(
    'its row reads `Running` and `Task 2: Prices · for 42 sec`, and links to the change',
    () => {
      assert.deepEqual(
        [change.status, change.live, change.note],
        ['Running', true, 'Task 2: Prices · for 42 sec'],
      );
      assert.equal(href, '#/changes/007');
    },
  );
});

scenario('web-inspection', 'Landed on home', { covers: landedRow }, async ({ run, then }) => {
  const item = { change: CHANGE, archivedAt: '2026-12-30T10:07:00.000Z', command: 'osq show 007' };
  const { change, href } = run(item, NOW, 'UTC');
  await then(
    'its row reads `Landed` and `Finished yesterday 10:07`, and links to the change',
    () => {
      assert.deepEqual([change.status, change.note], ['Landed', 'Finished yesterday 10:07']);
      assert.equal(href, '#/changes/007');
    },
  );
});

scenario(
  'web-inspection',
  'Row with nothing to open',
  { covers: ChangeRow },
  async ({ run, then }) => {
    const change = {
      id: 'a',
      title: 'Orders',
      status: 'Halted',
      tone: 'red',
      note: '',
      steps: [],
    } as const;
    const html = renderToStaticMarkup(createElement(run, { change }));
    await then('it is text, with no link and no button', () => {
      assert.match(html, /<b>Orders<\/b>/);
      assert.doesNotMatch(html, /<a|<button/);
    });
  },
);

scenario('web-inspection', 'Tap that worked', { covers: ActionResult }, async (test) => {
  const result = { exitCode: 0, stdout: 'ok', stderr: '', error: null };
  const draw = (verb: Verb): string =>
    renderToStaticMarkup(createElement(test.run, { result, verb }));
  await test.each('the bar says:', (row) => {
    assert.ok(draw(cell(row.tap) as Verb).includes(`${cell(row.says)}<`));
  });
  await test.then('the exit code and the output are one press away', () => {
    assert.match(draw('land'), /<details[\s\S]*Exit code 0\nok/);
  });
});
