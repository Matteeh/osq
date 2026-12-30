import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import type { DocsSite } from '../packages/ui/src/contracts.js';
import { DocsView } from '../packages/ui/src/docs/index.js';
import type { Route } from '../packages/ui/src/router.js';
import { loadConfig } from '../src/core/foundation/config.js';
import { buildDocsSite } from '../src/docs/docs-site.js';
import { docsProject } from './docs-support.js';

/** The docs document of the docs fixture. */
export async function fixtureSite(): Promise<DocsSite> {
  const root = await docsProject();
  return buildDocsSite(root, await loadConfig(root));
}

export const drawDocs = (site: DocsSite, route: Route, find = ''): string =>
  renderToStaticMarkup(createElement(DocsView, { site, route, find, onFind: () => {} }));

/** Each text the page shows, in order. */
export const words = (html: string): string[] =>
  html
    .replace(/<\/?(?:span|code|b)>/g, '')
    .replace(/<[^>]*>/g, '|')
    .split('|')
    .filter(Boolean);
