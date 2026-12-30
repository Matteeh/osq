import assert from 'node:assert/strict';
import { scenario } from '@matteeh/osq/testing';
import { renderToStaticMarkup } from 'react-dom/server';
import { Bars, Columns, Figures } from '../packages/design/react/index.js';

function drawNumbers(): { figures: string; bars: string; columns: string } {
  return {
    figures: renderToStaticMarkup(
      <Figures items={[{ label: 'Right on the first try', value: '93%', note: '91% before' }]} />,
    ),
    bars: renderToStaticMarkup(
      <Bars
        label="Why work stopped"
        rows={[
          { id: 'a', name: 'Check failed', size: 4, value: '4 times', href: '#/a' },
          { id: 'b', name: 'Ran out of time', size: 1, value: '1 time' },
        ]}
      />,
    ),
    columns: renderToStaticMarkup(
      <Columns
        label="Each week"
        columns={[
          { id: 'a', name: '21 Dec', size: 0 },
          { id: 'b', name: '28 Dec', size: 7 },
        ]}
      />,
    ),
  };
}

const words = (html: string): string[] =>
  html
    .replace(/<[^>]*>/g, '|')
    .split('|')
    .filter(Boolean);

scenario(
  'web-inspection',
  'Figures, bars and columns drawn',
  { covers: drawNumbers },
  async ({ run, then }) => {
    const { figures, bars, columns } = run();
    await then('the figure says its label, its value and its note, in that order', () =>
      assert.deepEqual(words(figures), ['Right on the first try', '93%', '91% before']),
    );
    await then(
      "each bar says its name and its value, and the second is a quarter of the first's length",
      () => {
        assert.deepEqual(words(bars), ['Check failed', '4 times', 'Ran out of time', '1 time']);
        assert.deepEqual(
          [...bars.matchAll(/--part:([\d.]+%)/g)].map((match) => match[1]),
          ['100%', '25%'],
        );
      },
    );
    await then('only the bar with an address is a link', () =>
      assert.deepEqual(bars.match(/<a [^>]*>[^<]*/g), ['<a href="#/a">Check failed']),
    );
    await then('the quiet week says `0`, and its column is not drawn', () => {
      assert.deepEqual(words(columns), ['0', '21 Dec', '7', '28 Dec']);
      assert.match(columns, /<li class="none"><div><b>0<\/b>/);
    });
  },
);
