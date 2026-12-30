import assert from 'node:assert/strict';
import { after } from 'node:test';
import { scenario } from '@matteeh/osq/testing';
import { cleanupDocsProjects } from './docs-support.js';
import { drawDocs, fixtureSite, words } from './ui-docs-support.js';

after(cleanupDocsProjects);

/** Every one of these is on the page, each after the one before it. */
function inOrder(html: string, texts: readonly string[]): void {
  const shown = words(html);
  let from = 0;
  for (const text of texts) {
    const at = shown.indexOf(text, from);
    assert.ok(at >= 0, `${text} after ${texts[texts.indexOf(text) - 1] ?? 'the start'}`);
    from = at + 1;
  }
}

scenario('web-inspection', 'Docs index in order', { covers: drawDocs }, async ({ run, then }) => {
  const site = await fixtureSite();
  const html = run(site, { name: 'docs' });
  await then(
    'the search field comes first, then `billing` with `pricing`, `ungrouped` with `invoices`, and `Decisions`',
    () => {
      assert.ok(html.indexOf('type="search"') < html.indexOf('billing'));
      inOrder(html, ['billing', 'pricing', 'ungrouped', 'invoices', 'Decisions']);
    },
  );
  await then('the decisions are 004, 002 and 001, in that order, each with its rule', () =>
    inOrder(html, [
      '004 Gapless Invoice Numbers',
      'Invoice numbers never repeat.',
      '002 Log Every Amount',
      'Every amount is logged.',
      '001 Money in Integer Cents',
    ]),
  );
  await then('003 is in a closed `details` that says `Replaced decisions: 1`', () => {
    const folded = html.slice(html.indexOf('<details'));
    assert.ok(folded.startsWith('<details class="osq-more"><summary>Replaced decisions: 1'));
    assert.match(folded, /href="#\/docs\/adrs\/003"/);
  });
  await then('`pricing` links to `#/docs/capabilities/pricing`', () =>
    assert.match(html, /<a href="#\/docs\/capabilities\/pricing"><b>pricing<\/b>/),
  );
  await then('words that nothing has give `Nothing has these words.`', () =>
    assert.match(run(site, { name: 'docs' }, 'zebra'), /Nothing has these words\./),
  );
});

scenario('web-inspection', 'Capability page', { covers: drawDocs }, async ({ run, then }) => {
  const site = await fixtureSite();
  const html = run(site, { name: 'docs-capability', capability: 'pricing' });
  await then(
    'its headings are `pricing`, `Requirements: 3`, `Decisions behind it` and `Newest changes to it`, in that order',
    () =>
      assert.deepEqual(
        [...html.matchAll(/<h[23][^>]*>([^<]*)</g)].map((match) => match[1]),
        ['pricing', 'Requirements: 3', 'Decisions behind it', 'Newest changes to it'],
      ),
  );
  await then(
    '`Volume pricing` is closed, and holds its SHALL sentence, its scenario, `quote src/pricing/quote.ts:33` and `test tests/pricing-quote.test.ts`',
    () => {
      const [, first = ''] = html.split('<details');
      assert.ok(first.startsWith(' class="osq-more"><summary>Volume pricing'));
      inOrder(first, [
        'The engine SHALL price every unit in a quote at the tier its quantity falls in.',
        'Volume discount tiers',
        'quote src/pricing/quote.ts:33',
        'test tests/pricing-quote.test.ts',
      ]);
    },
  );
  await then('change 007 links to `#/changes/007-change-7` with its goal and its date', () => {
    assert.match(html, /href="#\/changes\/007-change-7"/);
    inOrder(html, ['007 Change 7 goal.', '2026-10-07']);
  });
  await then('`Files it owns` comes last, closed, with each path', () => {
    const last = html.slice(html.lastIndexOf('<details'));
    assert.ok(last.startsWith('<details class="osq-more"><summary>Files it owns'));
    inOrder(last, ['src/pricing/**', 'tests/pricing-*.test.ts']);
  });
  await then('`invoices`, whose code is not linked, shows its scenarios and no code', () => {
    const invoices = run(site, { name: 'docs-capability', capability: 'invoices' });
    inOrder(invoices, ['Invoice numbers', 'Numbers are gapless']);
    assert.doesNotMatch(invoices, /docs-code/);
  });
});

scenario('web-inspection', 'Decision page', { covers: drawDocs }, async ({ run, then }) => {
  const site = await fixtureSite();
  const html = run(site, { name: 'docs-adr', number: '003' });
  await then(
    'it shows `Yearly Invoice Numbers`, `Decision 003`, `superseded`, `Replaced by 004`, `The rule` and the rule, in that order',
    () =>
      inOrder(html, [
        'Yearly Invoice Numbers',
        'Decision 003',
        'superseded',
        'Replaced by 004',
        'The rule',
        'Invoice numbers restart every year.',
      ]),
  );
  await then('`Replaced by 004` links to `#/docs/adrs/004`', () =>
    assert.match(html, /href="#\/docs\/adrs\/004">Replaced by 004</),
  );
  await then('`Applies to 1 capability` holds a link to `invoices`', () =>
    assert.match(
      html,
      /Applies to 1 capability.*<a href="#\/docs\/capabilities\/invoices">invoices<\/a>/,
    ),
  );
  await then('its text is drawn, with `Decision` as a heading', () =>
    assert.match(html, /<div class="osq-prose">.*<h3>(<span>)?Decision/),
  );
});

scenario(
  'web-inspection',
  'Docs pages that are not there',
  { covers: drawDocs },
  async ({ run, then }) => {
    const site = await fixtureSite();
    await then('both say `No such page.` and link back to `#/docs`', () => {
      for (const html of [
        run(site, { name: 'docs-capability', capability: 'missing' }),
        run(site, { name: 'docs-adr', number: '999' }),
      ]) {
        assert.match(html, /No such page\./);
        assert.match(html, /href="#\/docs">All docs</);
      }
    });
  },
);
