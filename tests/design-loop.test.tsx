import assert from 'node:assert/strict';
import { scenario } from '@matteeh/osq/testing';
import { renderToStaticMarkup } from 'react-dom/server';
import { type LoopChange, LoopPicture, type LoopStep } from '../packages/design/react/index.js';

const change = (n: number): LoopChange => ({
  id: `00${n}`,
  number: `00${n}`,
  title: `Change ${n}`,
  status: 'Ready to land',
  tone: 'green',
  href: `#c${n}`,
  waits: true,
});

const STEPS: readonly LoopStep[] = [
  { id: 'build', name: 'Build', note: 'One task at a time', changes: [] },
  {
    id: 'land',
    name: 'Land',
    note: 'You put it into the project',
    crowded: 'Crowded: 4 wait for you',
    changes: [1, 2, 3, 4].map(change),
  },
];

function drawLoop(): string {
  return renderToStaticMarkup(<LoopPicture label="The loop" steps={STEPS} moreHref="#all" />);
}

const words = (html: string): string => html.replace(/<[^>]*>/g, '|');

scenario('web-inspection', 'Loop picture drawn', { covers: drawLoop }, async ({ run, then }) => {
  const html = run();
  const [build = '', land = ''] = html.split('<li').slice(1);
  await then('the steps are one ordered list named `The loop`, in the order given', () => {
    assert.match(html, /<ol aria-label="The loop"><li/);
    assert.ok(words(build).includes('Build') && words(land).includes('Land'));
  });
  await then('the empty step says its note and holds no link', () => {
    assert.ok(words(build).includes('One task at a time'));
    assert.doesNotMatch(build, /<a /);
  });
  await then('the crowded step says `Crowded: 4 wait for you` instead of its note', () => {
    assert.ok(words(land).includes('Crowded: 4 wait for you'));
    assert.ok(!words(land).includes('You put it into the project'));
  });
  await then(
    'it links its first two changes with number, title and status, then `2 more` to every change',
    () => {
      const links = [...land.matchAll(/<a [^>]*href="([^"]+)"[^>]*>(.*?)<\/a>/g)];
      assert.deepEqual(
        links.map(([, href]) => href),
        ['#c1', '#c2', '#all'],
      );
      assert.match(words(links[0]?.[2] ?? ''), /001 \|?Change 1\|+Ready to land/);
      assert.ok(words(links[2]?.[2] ?? '').includes('2 more'));
    },
  );
});
