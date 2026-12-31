import type { ReactElement } from 'react';
import { ChangeRow } from '../../../design/react/change.js';
import type { HomeRow } from './rows-model.js';

export interface HomeListProps {
  /** Names the list's heading, for whoever hears the page. */
  readonly id: string;
  readonly title: string;
  /** The one line an empty list says. */
  readonly empty: string;
  readonly rows: readonly HomeRow[];
}

/**
 * One of home's lists: the rows of the changes list under a heading.
 *
 * @scenario web-inspection: Quiet repository
 * @adr 020
 * @adr 036
 */
export function HomeList({ id, title, empty, rows }: HomeListProps): ReactElement {
  return (
    <section className={`home-group ${id}`} aria-labelledby={`${id}-title`}>
      <h2 id={`${id}-title`} className="osq-heading">
        {title}
      </h2>
      {rows.length === 0 ? <p className="osq-note">{empty}</p> : null}
      {rows.map(({ change, href }, index) => (
        <ChangeRow key={`${change.id}-${index}`} change={change} href={href ?? undefined} />
      ))}
    </section>
  );
}
