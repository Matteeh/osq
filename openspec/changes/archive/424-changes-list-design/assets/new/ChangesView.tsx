import type { ReactElement } from 'react';
import { ChangeRow } from '../../../design/react/change.js';
import { Segmented } from '../../../design/react/form.js';
import type { WebGraph } from '../contracts.js';
import { routeToHash } from '../router.js';
import { type ChangeFilter, changeSummary, filterChanges } from './list-model.js';

export interface ChangesViewProps {
  readonly graph: WebGraph;
  /** Kept by the app, so it is still picked when you come back from a change. */
  readonly filter: ChangeFilter;
  readonly onFilter: (filter: ChangeFilter) => void;
}

const FILTERS: readonly { id: ChangeFilter; label: string }[] = [
  { id: 'open', label: 'Open' },
  { id: 'landed', label: 'Landed' },
  { id: 'rejected', label: 'Rejected' },
  { id: 'all', label: 'All' },
];

/** The changes route: the open changes first, and a filter for the others. */
export function ChangesView({ graph, filter, onFilter }: ChangesViewProps): ReactElement {
  const shown = filterChanges(graph.changes, filter);
  return (
    <section className="view osq osq-stack" aria-labelledby="changes-view-title">
      <div className="osq-row apart">
        <h2 id="changes-view-title" className="osq-title">
          Changes
        </h2>
        <Segmented label="Which changes" options={FILTERS} value={filter} onChange={onFilter} />
      </div>
      <output className="osq-note">
        {shown.length === 1 ? '1 change' : `${shown.length} changes`}
      </output>
      <div>
        {shown.map((node) => (
          <ChangeRow
            key={`${node.state}/${node.folderKey}`}
            change={changeSummary(node)}
            href={routeToHash({ name: 'change', folderKey: node.folderKey })}
          />
        ))}
      </div>
    </section>
  );
}
