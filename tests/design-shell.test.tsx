import assert from 'node:assert/strict';
import { scenario } from '@matteeh/osq/testing';
import { renderToStaticMarkup } from 'react-dom/server';
import { AppShell, type Page } from '../packages/design/react/index.js';

function drawShell(link: boolean, embedded: boolean): string {
  const pages: Page[] = [
    { id: 'home', label: 'Home', icon: 'home', waiting: 3 },
    { id: 'list', label: 'Changes', icon: 'list' },
  ];
  return renderToStaticMarkup(
    <AppShell
      brand="osq"
      page="home"
      pages={link ? pages.map((page) => ({ ...page, href: `#/${page.id}` })) : pages}
      embedded={embedded}
    >
      The page
    </AppShell>,
  );
}

/** Both menus: the one in the bar and the one at the bottom of a phone. */
const menus = (html: string): string[] => html.match(/<nav[\s\S]*?<\/nav>/g) ?? [];

scenario('web-inspection', 'Shell with links', { covers: drawShell }, async ({ run, then }) => {
  const html = run(true, false);
  await then('the bar and the phone menu each hold two links and no button', () => {
    assert.equal(menus(html).length, 2);
    for (const menu of menus(html)) {
      assert.equal(menu.match(/<a href="#\/(home|list)"/g)?.length, 2);
      assert.ok(!menu.includes('<button'));
    }
  });
  await then('the `Home` link alone has `aria-current="page"` and says `3 need you`', () => {
    for (const menu of menus(html)) {
      const [home, changes] = menu.split('</a>');
      assert.ok(home.includes('aria-current="page"') && !changes.includes('aria-current'));
      assert.match(home, /Home<span class="osq-count" role="img" aria-label="3 need you">3</);
    }
  });
  await then('the page is a `main` and the shell has the class `window`', () => {
    assert.match(html, /<main class="osq-page">The page<\/main>/);
    assert.match(html, /class="osq osq-shell window"/);
  });
});

scenario('web-inspection', 'Shell in a box', { covers: drawShell }, async ({ run, then }) => {
  const html = run(false, true);
  await then('its menu entries are buttons, it has no `main` and no class `window`', () => {
    for (const menu of menus(html)) {
      assert.equal(menu.match(/<button type="button"/g)?.length, 2);
      assert.ok(!menu.includes('<a '));
    }
    assert.ok(!html.includes('<main') && !html.includes('window'));
  });
});
