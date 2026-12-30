import assert from 'node:assert/strict';
import { scenario } from '@matteeh/osq/testing';
import { renderToStaticMarkup } from 'react-dom/server';
import { App } from '../packages/ui/src/app.js';
import type { Inbox } from '../packages/ui/src/contracts.js';
import type { DashboardSnapshot } from '../packages/ui/src/data.js';
import {
  ScreenGuard,
  menuIdOf,
  menuPages,
  pageTitle,
  screenReady,
} from '../packages/ui/src/frame/index.js';
import { parseHash } from '../packages/ui/src/router.js';

const EMPTY: DashboardSnapshot = { report: null, graph: null, inbox: null, change: null };
const INBOX: Inbox = { needsYou: [], running: [], landed: [] };
const plain = (cell: string): string => cell.replaceAll('`', '');
const words = (html: string): string => html.replace(/<[^>]*>/g, ' ').replace(/\s+/g, ' ');

function draw(documents: Partial<DashboardSnapshot>, loading: boolean): string {
  return renderToStaticMarkup(
    <App
      route={{ name: 'home' }}
      documents={{ ...EMPTY, ...documents }}
      loading={loading}
      error={null}
      onNavigate={() => {}}
      onRefresh={() => {}}
    />,
  );
}

scenario(
  'web-inspection',
  'Menu of the dashboard',
  { covers: menuPages },
  async ({ run, then }) => {
    const pages = run(4);
    await then(
      'the entries are `Home` at `#/`, `Changes` at `#/changes`, `System` at `#/system`, `Report` at `#/report` and `Docs` at `#/docs`, in that order',
      () =>
        assert.deepEqual(
          pages.map(({ label, href }) => [label, href]),
          [
            ['Home', '#/'],
            ['Changes', '#/changes'],
            ['System', '#/system'],
            ['Report', '#/report'],
            ['Docs', '#/docs'],
          ],
        ),
    );
    await then('only `Home` carries the 4', () =>
      assert.deepEqual(
        pages.map((page) => page.waiting),
        [4, undefined, undefined, undefined, undefined],
      ),
    );
  },
);

scenario(
  'web-inspection',
  'Menu entry and title of a route',
  { covers: menuIdOf },
  async ({ run, each }) => {
    await each('the menu marks this entry and the tab has this title:', (row) => {
      const route = parseHash(plain(row.address));
      assert.ok(route);
      const id = run(route);
      assert.equal(menuPages(undefined).find((page) => page.id === id)?.label, plain(row.entry));
      assert.equal(pageTitle(route), plain(row.title));
    });
  },
);

scenario('web-inspection', 'First load of a screen', { covers: draw }, async ({ run, then }) => {
  const first = run({}, true);
  const again = run({ inbox: INBOX }, true);
  const done = run({ inbox: INBOX }, false);
  await then('before the inbox is there, the page says `Loading…` and nothing else', () => {
    assert.match(
      words(first.slice(first.indexOf('<main'), first.indexOf('</main>'))),
      /^ Loading… $/,
    );
    assert.equal(screenReady({ name: 'home' }, EMPTY), false);
  });
  await then('while it is read again, the screen stays and the button says `Refreshing…`', () => {
    assert.ok(again.includes('aria-label="Home"') && !again.includes('Loading…'));
    assert.ok(again.includes('>Refreshing…</button>'));
  });
  await then('afterwards the button says `Refresh`', () =>
    assert.ok(done.includes('>Refresh</button>')),
  );
});

/** A guard as React drives it: the error becomes state, then it draws again. */
function drawGuard(error: Error | null): string {
  const guard = new ScreenGuard({ documents: EMPTY, onRetry: () => {}, children: 'The screen' });
  if (error !== null) guard.state = ScreenGuard.getDerivedStateFromError(error);
  return renderToStaticMarkup(guard.render());
}

scenario('web-inspection', 'A screen that breaks', { covers: drawGuard }, async ({ run, then }) => {
  await then(
    'the screen is replaced by an alert with `This screen could not be shown`, the error text and a `Try again` button',
    () => {
      const html = run(new Error('no title'));
      assert.match(html, /role="alert"/);
      assert.match(words(html), /This screen could not be shown .* no title Try again/);
      assert.ok(!html.includes('The screen<'));
    },
  );
  await then('without an error the screen is drawn as it is', () =>
    assert.equal(run(null), 'The screen'),
  );
  await then('new documents give the screen another try, and the same ones do not', () => {
    const tries: unknown[] = [];
    const props = { documents: { ...EMPTY }, onRetry: () => {}, children: 'The screen' };
    const guard = new ScreenGuard(props);
    guard.setState = (next: unknown) => void tries.push(next);
    guard.state = ScreenGuard.getDerivedStateFromError(new Error('no title'));
    guard.componentDidUpdate(props);
    assert.deepEqual(tries, []);
    guard.componentDidUpdate({ ...props, documents: EMPTY });
    assert.deepEqual(tries, [{ problem: null }]);
  });
});
