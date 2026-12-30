import type { ReactElement } from 'react';
import type { DocsSite } from '../contracts.js';
import type { Route } from '../router.js';
import { DocsAdr } from './DocsAdr.js';
import { DocsCapability } from './DocsCapability.js';
import { DocsIndex } from './DocsIndex.js';
import { DocsBack } from './parts.js';

export interface DocsViewProps {
  readonly site: DocsSite;
  readonly route: Route;
  readonly find: string;
  readonly onFind: (find: string) => void;
}

/** A name or number the docs lack. */
function NoSuchPage(): ReactElement {
  return (
    <section className="view osq">
      <DocsBack />
      <p className="osq-text">No such page.</p>
    </section>
  );
}

/**
 * The docs screen: the index, one capability or one decision, chosen by the route.
 *
 * @scenario web-inspection: Docs pages that are not there
 * @adr 020
 */
export function DocsView({ site, route, find, onFind }: DocsViewProps): ReactElement {
  if (route.name === 'docs-capability') {
    const page = site.capabilities.find((entry) => entry.name === route.capability);
    return page === undefined ? <NoSuchPage /> : <DocsCapability page={page} />;
  }
  if (route.name === 'docs-adr') {
    const page = site.adrs.find((entry) => entry.number === route.number);
    return page === undefined ? <NoSuchPage /> : <DocsAdr page={page} />;
  }
  return <DocsIndex site={site} find={find} onFind={onFind} />;
}
