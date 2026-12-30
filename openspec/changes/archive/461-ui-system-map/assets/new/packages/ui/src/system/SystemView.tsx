import type { ReactElement } from 'react';
import { cx } from '../../../design/react/basics.js';
import { ChangeMark } from '../../../design/react/change.js';
import { Segmented, SelectField } from '../../../design/react/form.js';
import type { DocsSite, WebGraph } from '../contracts.js';
import { routeToHash } from '../router.js';
import { type SystemLayer, type SystemPart, type SystemPick, systemMap } from './system-model.js';

export interface SystemViewProps {
  readonly site: DocsSite;
  readonly graph: WebGraph;
  /** Kept by the app, so it is still picked when you come back from a part. */
  readonly pick: SystemPick;
  readonly onPick: (pick: SystemPick) => void;
}

const LAYERS: readonly { id: SystemLayer; label: string }[] = [
  { id: 'now', label: 'Now' },
  { id: 'decisions', label: 'Decisions' },
  { id: 'gaps', label: 'Gaps' },
  { id: 'trouble', label: 'Trouble' },
];

const NO_DECISION = 'Pick one';

function PartCard({ part }: { readonly part: SystemPart }): ReactElement {
  return (
    <a
      className={cx('osq-card system-part', part.look)}
      href={routeToHash({ name: 'docs-capability', capability: part.id })}
    >
      <b>{part.id}</b>
      <small>
        {part.changes.length > 0
          ? part.changes.map((change) => <ChangeMark key={change.id} change={change} />)
          : part.note}
      </small>
    </a>
  );
}

function DecisionPicker({ site, pick, onPick }: Omit<SystemViewProps, 'graph'>): ReactElement {
  const names = new Map(site.adrs.map((page) => [`${page.number} ${page.title}`, page.number]));
  const picked = [...names].find(([, number]) => number === pick.decision)?.[0] ?? NO_DECISION;
  return (
    <div className="system-decision">
      <SelectField
        label="Decision"
        options={[NO_DECISION, ...names.keys()]}
        value={picked}
        onChange={(event) =>
          onPick({ ...pick, decision: names.get(event.currentTarget.value) ?? null })
        }
      />
    </div>
  );
}

/**
 * The system map: every part of the software by group, with one layer on it. A
 * press on a part opens what it does, its decisions, tests and changes.
 *
 * @scenario web-inspection: System map drawn
 * @adr 020
 * @adr 036
 */
export function SystemView({ site, graph, pick, onPick }: SystemViewProps): ReactElement {
  const { summary, groups } = systemMap(site, graph, pick);
  return (
    <section className="view osq osq-stack" aria-labelledby="system-view-title">
      <div className="osq-row apart">
        <h2 id="system-view-title" className="osq-title">
          System
        </h2>
        <Segmented
          label="What to show"
          options={LAYERS}
          value={pick.layer}
          onChange={(layer) => onPick({ ...pick, layer })}
        />
      </div>
      {pick.layer === 'decisions' ? (
        <DecisionPicker site={site} pick={pick} onPick={onPick} />
      ) : null}
      <output className="osq-text">{summary}</output>
      <div className="system-groups">
        {groups.map((group) => (
          <section key={group.name} className="osq-stack tight">
            <h3 className="osq-subheading">{group.name}</h3>
            <div className="system-parts">
              {group.parts.map((part) => (
                <PartCard key={part.id} part={part} />
              ))}
            </div>
          </section>
        ))}
      </div>
    </section>
  );
}
