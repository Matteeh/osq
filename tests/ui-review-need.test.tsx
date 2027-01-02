import assert from 'node:assert/strict';
import { scenario } from '@matteeh/osq/testing';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { PageBlock } from '../packages/ui/src/change/PageBlock.js';
import { needWords } from '../packages/ui/src/change/need-model.js';
import { changePage } from '../packages/ui/src/change/page-model.js';
import { changeSummary } from '../packages/ui/src/changes/index.js';
import type { WebGraph, WebReviewNeed } from '../packages/ui/src/contracts.js';
import { needsYouRow } from '../packages/ui/src/home/index.js';
import { next, webChange, webReview } from './ui-change-support.js';

const plain = (cell: string): string => cell.replaceAll('`', '');

const QUICK: WebReviewNeed = { level: 'quick', reasons: ['Only 1 task and 1 requirement'] };
const CAREFUL: WebReviewNeed = {
  level: 'careful',
  reasons: ['Removes 1 requirement', 'Has 3 tasks'],
};

const nothing = { cost: null, costCoverage: { reported: 0, total: 0 }, tokens: [], durations: [] };
const observation = { ...nothing, firstAttemptPass: { reported: 0, total: 0 } };

const node = (reviewNeed?: WebReviewNeed): WebGraph['changes'][number] => ({
  kind: 'change',
  folderKey: '007-prices',
  id: 7,
  slug: 'prices',
  title: 'Prices',
  state: 'active',
  created: null,
  approved: null,
  landed: null,
  rejection: null,
  planner: null,
  taskCount: 1,
  nextStep: { state: 'ready-for-approval', command: null, detail: null },
  attempts: 0,
  execution: observation,
  planning: observation,
  ...(reviewNeed && { reviewNeed }),
});

scenario(
  'web-inspection',
  'How much review in words',
  { covers: needWords },
  async ({ run, each, then }) => {
    await each('it says:', (row) => {
      const level = plain(row.level) as WebReviewNeed['level'];
      const words = run({ level, reasons: ['One', 'Two'] });
      assert.deepEqual(
        [words?.title, words?.tone, words?.why],
        [plain(row.words), plain(row.tone), 'One. Two.'],
      );
    });
    await then('without a level, and with one the page does not know, it says nothing', () => {
      assert.equal(run(undefined), null);
      assert.equal(run(null), null);
      assert.equal(run({ level: 'later' as 'quick', reasons: [] }), null);
    });
  },
);

scenario(
  'web-inspection',
  'How much review before approving',
  { covers: PageBlock },
  async ({ run, then }) => {
    const block = (need?: WebReviewNeed): string => {
      const change = webChange({
        ...next('ready-for-approval'),
        review: { ...webReview(), ...(need && { need }) },
      });
      const page = changePage(change);
      return renderToStaticMarkup(
        createElement(run, { change, page, onOpenNotice: () => undefined }),
      );
    };
    await then(
      'the block starts with `Read carefully` and `Removes 1 requirement. Has 3 tasks.`, before the notices',
      () => {
        const html = block(CAREFUL);
        const places = [
          'Read carefully',
          'Removes 1 requirement. Has 3 tasks.',
          'Nothing unusual',
        ].map((text) => html.indexOf(text));
        assert.ok(places.every((place) => place >= 0));
        assert.deepEqual(
          places,
          [...places].sort((a, b) => a - b),
        );
      },
    );
    await then('without a level it starts with the notices', () => {
      assert.doesNotMatch(block(), /Quick look|Normal review|Read carefully/);
    });
  },
);

scenario('web-inspection', 'Review level in a row', { covers: changeSummary }, async (test) => {
  await test.then('its note is `Quick look · 0 of 1 task done`', () =>
    assert.equal(test.run(node(QUICK)).note, 'Quick look · 0 of 1 task done'),
  );
  await test.then('without a level it is `0 of 1 task done`', () =>
    assert.equal(test.run(node()).note, '0 of 1 task done'),
  );
});

scenario(
  'web-inspection',
  'Review level on home',
  { covers: needsYouRow },
  async ({ run, then }) => {
    const item = {
      kind: 'approval',
      change: { id: '007', title: 'Prices' },
      task: null,
      command: 'osq approve 007',
    } as unknown as Parameters<typeof needsYouRow>[0];
    const graph = (need?: WebReviewNeed): WebGraph => ({
      capabilities: [],
      changes: [node(need)],
      edges: [],
    });
    await then('its row says `Quick look. Only 1 task and 1 requirement.`', () =>
      assert.equal(
        run(item, graph(QUICK)).change.note,
        'Quick look. Only 1 task and 1 requirement.',
      ),
    );
    await then(
      'it says `Read the plan, then approve it.` before the graph has loaded and without a level',
      () => {
        for (const known of [null, graph()]) {
          assert.equal(run(item, known).change.note, 'Read the plan, then approve it.');
        }
      },
    );
  },
);
