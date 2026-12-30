import type { ReactElement } from 'react';
import { More } from '../../../design/react/basics.js';
import type { MetricsReport } from '../contracts.js';
import { short, timeText, whole } from './words.js';

/** Label and value of every total since the start. */
function totals(report: MetricsReport): readonly (readonly [string, string])[] {
  const { now, specs, tokens, history, planning, durations } = report;
  const states = [
    `${whole(now.verified)} done`,
    `${whole(now.manual)} done by hand`,
    `${whole(now.running)} running`,
    `${whole(now.pending)} waiting`,
    `${whole(now.dead)} stopped`,
    `${whole(now.regressed)} passed before and fail now`,
  ];
  if (now.unmarked > 0) states.push(`${whole(now.unmarked)} unmarked`);
  const { reportedAttempts, totalAttempts } = history.cost.coverage;
  const { reportedSessions, totalSessions } = planning.coverage;
  return [
    ['Changes', `${whole(specs.archived)} finished, ${whole(specs.active)} open`],
    ['Tasks', states.join(', ')],
    [
      'Cost of building',
      `${history.cost.formattedTotal}, reported by ${whole(reportedAttempts)} of ${whole(totalAttempts)} attempts`,
    ],
    [
      'Cost of planning',
      `${planning.cost.formattedTotal}, reported by ${whole(reportedSessions)} of ${whole(totalSessions)} sessions`,
    ],
    ['Tokens', `${short(tokens.total)}, ${tokens.cacheSharePercent}% of the input from the cache`],
    [
      'Time agents worked',
      `${timeText(durations.totalSeconds)}, ${timeText(durations.avgSeconds)} a task`,
    ],
  ];
}

/**
 * The totals since the start, folded away under the report.
 *
 * @scenario web-inspection: All numbers since the start
 * @adr 020
 */
export function AllNumbers({ report }: { readonly report: MetricsReport }): ReactElement {
  return (
    <More label="All numbers since the start">
      <dl className="osq-facts">
        {totals(report).map(([label, value]) => (
          <div key={label} className="report-fact">
            <dt>{label}</dt>
            <dd>{value}</dd>
          </div>
        ))}
      </dl>
    </More>
  );
}
