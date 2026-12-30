import type { ReactElement, ReactNode } from 'react';
import { More } from '../../../design/react/basics.js';
import { type Bar, Bars, Columns, Figures } from '../../../design/react/figures.js';
import type { MetricsReport, WebGraph } from '../contracts.js';
import { AllNumbers } from './AllNumbers.js';
import { busiest, costliest, finishedChanges, headline, stops, weeks } from './report-model.js';

export interface ReportViewProps {
  readonly report: MetricsReport;
  readonly graph: WebGraph;
}

/** This many bars are drawn; the others are one press away. */
const SHOWN = 5;

interface PartProps {
  readonly title: string;
  readonly note: string;
  readonly children: ReactNode;
}

function Part({ title, note, children }: PartProps): ReactElement {
  return (
    <section className="osq-card osq-stack">
      <div>
        <h3 className="osq-heading">{title}</h3>
        <p className="osq-note">{note}</p>
      </div>
      {children}
    </section>
  );
}

interface TopProps {
  readonly title: string;
  readonly note: string;
  readonly rows: readonly Bar[];
  /** What to say when there is nothing to draw. */
  readonly none: string;
}

function Top({ title, note, rows, none }: TopProps): ReactElement {
  const rest = rows.slice(SHOWN);
  return (
    <Part title={title} note={note}>
      {rows.length === 0 ? (
        <p className="osq-text">{none}</p>
      ) : (
        <Bars label={title} rows={rows.slice(0, SHOWN)} />
      )}
      {rest.length > 0 && (
        <More label={`${rest.length} more`}>
          <ul className="osq-list">
            {rest.map((row) => (
              <li key={row.id}>
                {row.href ? <a href={row.href}>{row.name}</a> : row.name}: {row.value}
              </li>
            ))}
          </ul>
        </More>
      )}
    </Part>
  );
}

/**
 * The report: how the newest changes went next to the ones before them, then
 * how many finish, why work stops, what costs most and where the work is.
 *
 * @scenario web-inspection: Report in order
 * @scenario web-inspection: Report before anything finished
 * @adr 020
 * @adr 036
 */
export function ReportView({ report, graph }: ReportViewProps): ReactElement {
  const changes = finishedChanges(graph);
  const reasons = stops(report);
  if (changes.length === 0) {
    return (
      <section className="view osq osq-stack" aria-labelledby="report-view-title">
        <h2 id="report-view-title" className="osq-title">
          Report
        </h2>
        <p className="osq-text">The numbers come here when the first change is finished.</p>
        <AllNumbers report={report} />
      </section>
    );
  }
  const top = headline(changes);
  const stopped = reasons.reduce((all, reason) => all + reason.size, 0);
  return (
    <section className="view osq osq-stack" aria-labelledby="report-view-title">
      <h2 id="report-view-title" className="osq-title">
        Report
      </h2>
      <div>
        <h3 className="osq-heading">{top.title}</h3>
        <p className="osq-note">{top.note}</p>
      </div>
      <Figures items={top.figures} />
      <div className="report-parts">
        <Part title="Finished each week" note="Changes per week, by the Monday it starts on">
          <Columns label="Finished each week" columns={weeks(changes)} />
        </Part>
        <Top
          title="Why work stopped"
          note={`${stopped} times since the start`}
          rows={reasons}
          none="Nothing has stopped so far."
        />
        <Top
          title="Cost the most"
          note={top.title}
          rows={costliest(changes)}
          none="No cost was recorded."
        />
        <Top
          title="Changed the most"
          note={top.title}
          rows={busiest(graph, changes)}
          none="These changes changed no capability."
        />
      </div>
      <AllNumbers report={report} />
    </section>
  );
}
