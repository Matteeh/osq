import type { ReactElement } from 'react';
import { plainWords } from '../../../design/react/prose-model.js';
import { routeToHash } from '../router.js';
import type { DecisionDoc } from './docs-model.js';

interface RowProps {
  readonly href: string;
  readonly title: string;
  readonly note?: string;
}

/** One line that opens another page. */
export function DocsRow({ href, title, note }: RowProps): ReactElement {
  return (
    <div className="osq-item">
      <a href={href}>
        <b>{title}</b>
        {note ? <small>{plainWords(note)}</small> : null}
      </a>
    </div>
  );
}

/** One decision as a line: its number, its title and the rule it sets. */
export function DecisionRow({
  page,
}: { readonly page: Pick<DecisionDoc, 'number' | 'title' | 'rule'> }): ReactElement {
  return (
    <DocsRow
      href={routeToHash({ name: 'docs-adr', number: page.number })}
      title={`${page.number} ${page.title}`}
      note={page.rule}
    />
  );
}

/** The way back to the index. */
export function DocsBack(): ReactElement {
  return (
    <a className="docs-back" href={routeToHash({ name: 'docs' })}>
      All docs
    </a>
  );
}
