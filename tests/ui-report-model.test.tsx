import assert from 'node:assert/strict';
import { scenario } from '@matteeh/osq/testing';
import {
  busiest,
  costliest,
  finishedChanges,
  headline,
  stops,
  weeks,
} from '../packages/ui/src/report/report-model.js';
import { percent, short, span, timeText } from '../packages/ui/src/report/words.js';
import { DAY, HOUR, graphOf, made, reportOf } from './ui-report-support.js';

const NEWEST = Date.parse('2026-12-30T12:00:00.000Z');
const iso = (ms: number): string => new Date(ms).toISOString();
const numbers = (length: number): number[] => Array.from({ length }, (_, index) => index);

scenario(
  'web-inspection',
  'Finished changes',
  { covers: finishedChanges },
  async ({ run, then }) => {
    const found = run(
      graphOf([
        made({ id: 1, landed: '2026-12-01T10:00:00.000Z' }),
        made({ id: 2, landed: null }),
        made({ id: 3, landed: 'someday' }),
        made({ id: 4, landed: null, state: 'active' }),
        made({ id: 5, landed: '2026-12-02T10:00:00.000Z', state: 'rejected' }),
        made({ id: 6, landed: '2026-12-03T10:00:00.000Z' }),
      ]),
    );
    await then('they are 6 and then 1', () =>
      assert.deepEqual(
        found.map((node) => node.id),
        [6, 1],
      ),
    );
  },
);

scenario(
  'web-inspection',
  'The last changes in numbers',
  { covers: headline },
  async ({ run, each }) => {
    const now = numbers(30).map((i) =>
      made({
        id: 100 - i,
        landed: iso(NEWEST - i * HOUR),
        cost: i % 2 === 0 ? 0.1 : 0.3,
        durations: [600, 600],
        pass: i === 0 ? [1, 2] : [2, 2],
      }),
    );
    const before = numbers(30).map((i) =>
      made({
        id: 60 - i,
        landed: iso(NEWEST - (i + 10) * DAY),
        cost: 0.5,
        durations: [2400],
        pass: i % 2 === 0 ? [1, 2] : [2, 2],
      }),
    );
    const { figures } = run([...now, ...before]);
    await each('the numbers are as below:', (row) => {
      const figure = figures.find((one) => one.label === row.label);
      assert.deepEqual([figure?.value, figure?.note], [row.value, row.note]);
    });
  },
);

scenario(
  'web-inspection',
  'Numbers osq did not record',
  { covers: headline },
  async ({ run, then }) => {
    const top = run(
      numbers(10).map((i) =>
        made({ id: i, landed: iso(NEWEST - i * HOUR), durations: i < 4 ? [60] : [] }),
      ),
    );
    const [, , cost, time] = top.figures;
    await then('the cost says `not reported` and `known for 0 of 10`', () =>
      assert.deepEqual([cost.value, cost.note], ['not reported', 'known for 0 of 10']),
    );
    await then('the time says `not recorded` and `known for 4 of 10`', () =>
      assert.deepEqual([time.value, time.note], ['not recorded', 'known for 4 of 10']),
    );
    await then('the note says `There are too few to compare with yet.`', () =>
      assert.equal(top.note, 'There are too few to compare with yet.'),
    );
  },
);

scenario('web-inspection', 'Changes per week', { covers: weeks }, async ({ run, then }) => {
  const days = ['2026-12-30', '2026-12-28', '2026-12-27', '2026-11-09', '2026-11-08'];
  const columns = run(days.map((day, id) => made({ id, landed: `${day}T12:00:00.000Z` })));
  await then('the columns are `9 Nov` to `28 Dec` with 1, 0, 0, 0, 0, 0, 1 and 2', () => {
    assert.equal(columns[0].name, '9 Nov');
    assert.equal(columns[7].name, '28 Dec');
    assert.deepEqual(
      columns.map((column) => column.size),
      [1, 0, 0, 0, 0, 0, 1, 2],
    );
  });
});

scenario('web-inspection', 'Why work stopped', { covers: stops }, async ({ run, then }) => {
  const rows = run(reportOf({ timeout: 2, change_verify_red: 5, brand_new: 3 }));
  await then(
    "the rows are `The whole project's check failed after this task` with 5, `brand_new` with 3 and `It ran out of time` with 2",
    () =>
      assert.deepEqual(
        rows.map((row) => [row.name, row.value]),
        [
          ["The whole project's check failed after this task", '5'],
          ['brand_new', '3'],
          ['It ran out of time', '2'],
        ],
      ),
  );
});

scenario(
  'web-inspection',
  'Most expensive changes',
  { covers: costliest },
  async ({ run, then }) => {
    const rows = run([
      made({ id: 7, landed: iso(NEWEST), cost: 0.1 }),
      made({ id: 6, landed: iso(NEWEST - HOUR) }),
      made({ id: 5, landed: iso(NEWEST - DAY), cost: 0.4 }),
    ]);
    await then('5 comes first with `$0.40`, then 7 with `$0.10`, and 6 is not there', () =>
      assert.deepEqual(
        rows.map((row) => [row.name, row.value]),
        [
          ['5 Change 5', '$0.40'],
          ['7 Change 7', '$0.10'],
        ],
      ),
    );
    await then('each opens its change', () =>
      assert.deepEqual(
        rows.map((row) => row.href),
        ['#/changes/5-change', '#/changes/7-change'],
      ),
    );
  },
);

scenario('web-inspection', 'Where the work was', { covers: busiest }, async ({ run, then }) => {
  const changes = numbers(31).map((i) => made({ id: 100 - i, landed: iso(NEWEST - i * HOUR) }));
  const writes = [
    ['100-change', 'billing'],
    ['100-change', 'billing'],
    ['100-change', 'pricing'],
    ['99-change', 'pricing'],
    ['70-change', 'billing'],
  ] as const;
  const rows = run(graphOf(changes, writes), changes);
  await then('`pricing` comes first with `2 changes`, then `billing` with `1 change`', () =>
    assert.deepEqual(
      rows.map((row) => [row.name, row.value]),
      [
        ['pricing', '2 changes'],
        ['billing', '1 change'],
      ],
    ),
  );
  await then('each opens its docs page', () =>
    assert.equal(rows[0].href, '#/docs/capabilities/pricing'),
  );
});

const SAY = {
  part: percent,
  hours: (value: number) => span(value * HOUR),
  seconds: timeText,
  tokens: short,
};

function say(kind: keyof typeof SAY, value: number): string {
  return SAY[kind](value);
}

scenario('web-inspection', 'Numbers in words', { covers: say }, async ({ run, each }) => {
  await each('it reads as below:', (row) =>
    assert.equal(run(row.kind as keyof typeof SAY, Number(row.number)), row.text),
  );
});
