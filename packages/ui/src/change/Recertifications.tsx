import type { ReactElement } from 'react';
import { Raw } from '../../../design/react/basics.js';
import type { WebChange } from '../contracts.js';
import { UNAVAILABLE, formatExitCode, formatTimeout, formatTimestamp } from './format.js';

type Recertification = WebChange['tasks'][number]['recertifications'][number];

export interface RecertificationsProps {
  readonly rows: readonly Recertification[];
}

/** One entry per time a human passed the task again, in recorded order. */
export function Recertifications({ rows }: RecertificationsProps): ReactElement {
  if (rows.length === 0) return <p className="osq-note">No recertifications recorded.</p>;
  return (
    <ol className="osq-list">
      {rows.map((row, index) => (
        // biome-ignore lint/suspicious/noArrayIndexKey: recorded rows have no id and never move
        <li key={index}>
          {row.outcome ?? UNAVAILABLE} by {row.actor} · {formatTimestamp(row.timestamp)} · exit{' '}
          {formatExitCode(row.exitCode)} · {formatTimeout(row.timedOut)}
          <Raw code>{row.verify ?? UNAVAILABLE}</Raw>
          <ul className="osq-list">
            {row.differingPaths.map((path) => (
              <li key={path}>
                {path}:{' '}
                {row.attribution.find((item) => item.path === path)?.attribution ?? UNAVAILABLE}
              </li>
            ))}
          </ul>
        </li>
      ))}
    </ol>
  );
}
