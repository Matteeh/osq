import assert from 'node:assert/strict';
import { scenario } from '@matteeh/osq/testing';
import { renderToStaticMarkup } from 'react-dom/server';
import { AllNumbers } from '../packages/ui/src/report/AllNumbers.js';
import { ReportView } from '../packages/ui/src/report/index.js';
import { graphOf, made, reportOf } from './ui-report-support.js';

const REASONS = ['blocked', 'crashed', 'no_result', 'timeout', 'verify_red', 'entry_missing'];

function drawReport(finished: number): string {
  const changes = Array.from({ length: finished }, (_, id) =>
    made({ id, landed: `2026-12-${String(id + 1).padStart(2, '0')}T12:00:00.000Z`, cost: 0.1 }),
  );
  return renderToStaticMarkup(
    <ReportView
      report={reportOf(Object.fromEntries(REASONS.map((name, index) => [name, 9 - index])))}
      graph={graphOf(changes, [['0-change', 'billing']])}
    />,
  );
}

scenario('web-inspection', 'Report in order', { covers: drawReport }, async ({ run, then }) => {
  const html = run(3);
  await then(
    'its headings are `Report`, `The last 3 finished changes`, `Finished each week`, `Why work stopped`, `Cost the most` and `Changed the most`, in that order',
    () =>
      assert.deepEqual(
        [...html.matchAll(/<h[1-6][^>]*>([^<]*)</g)].map((match) => match[1]),
        [
          'Report',
          'The last 3 finished changes',
          'Finished each week',
          'Why work stopped',
          'Cost the most',
          'Changed the most',
        ],
      ),
  );
  await then(
    'five reasons are drawn, and the sixth is in a closed `details` that says `1 more`',
    () => {
      const part = html.slice(html.indexOf('Why work stopped'), html.indexOf('Cost the most'));
      const [drawn, folded] = part.split('<details');
      assert.equal((drawn.match(/<li>/g) ?? []).length, 5);
      assert.ok(folded.startsWith(' class="osq-more"><summary>1 more'));
      assert.match(folded, /A file the plan points to is not there: 4/);
    },
  );
  await then('`All numbers since the start` comes last, closed', () => {
    const last = html.slice(html.lastIndexOf('<details'));
    assert.match(last, /^<details class="osq-more"><summary>All numbers since the start/);
  });
});

scenario(
  'web-inspection',
  'Report before anything finished',
  { covers: drawReport },
  async ({ run, then }) => {
    const html = run(0);
    await then(
      'it says `The numbers come here when the first change is finished.` and draws no bar and no column',
      () => {
        assert.match(html, /The numbers come here when the first change is finished\./);
        assert.doesNotMatch(html, /osq-bars|osq-columns|osq-figures/);
      },
    );
  },
);

function drawTotals(unmarked: number): string {
  return renderToStaticMarkup(<AllNumbers report={reportOf({}, unmarked)} />);
}

scenario(
  'web-inspection',
  'All numbers since the start',
  { covers: drawTotals },
  async ({ run, then }) => {
    const html = run(8);
    await then('the tasks say `1,338 done` and `8 unmarked`', () => {
      assert.match(html, /1,338 done/);
      assert.match(html, /8 unmarked/);
    });
    await then('the cost of building says `$109.70, reported by 1,507 of 1,554 attempts`', () =>
      assert.ok(html.includes('$109.70, reported by 1,507 of 1,554 attempts')),
    );
    await then('the time says `732 h 6 min, 33 min a task`', () =>
      assert.ok(html.includes('732 h 6 min, 33 min a task')),
    );
    await then('without unmarked tasks the word `unmarked` is not there', () =>
      assert.doesNotMatch(run(0), /unmarked/),
    );
  },
);
