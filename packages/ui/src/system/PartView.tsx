import type { ReactElement, ReactNode } from 'react';
import { More } from '../../../design/react/basics.js';
import { ChangeMark } from '../../../design/react/change.js';
import { Figures } from '../../../design/react/figures.js';
import { Prose } from '../../../design/react/prose.js';
import type { DocsSite, LinksDocument, WebGraph } from '../contracts.js';
import { SYSTEM_ROUTE, routeToHash } from '../router.js';
import { type PartFacts, type PartUses, partFacts, partUses } from './part-model.js';

export interface PartViewProps {
  readonly site: DocsSite;
  readonly graph: WebGraph;
  /** Missing while it loads, null on a server that cannot tell. */
  readonly links?: LinksDocument | null;
  readonly name: string;
}

function PartLinks({ names }: { readonly names: readonly string[] }): ReactElement {
  return (
    <ul className="system-names">
      {names.map((name) => (
        <li key={name}>
          <a href={routeToHash({ name: 'system-part', part: name })}>{name}</a>
        </li>
      ))}
    </ul>
  );
}

function Column({
  title,
  names,
  none,
  children,
}: {
  readonly title: string;
  readonly names: readonly string[];
  readonly none: string;
  readonly children?: ReactNode;
}): ReactElement {
  return (
    <section>
      <h4 className="osq-subheading">{title}</h4>
      {names.length === 0 ? <p className="osq-note">{none}</p> : <PartLinks names={names} />}
      {children}
    </section>
  );
}

/** Three columns with an arrow between them, or one under the other on a phone. */
function Uses({ name, uses }: { readonly name: string; readonly uses: PartUses }): ReactElement {
  return (
    <>
      <p className="osq-text">{uses.summary}</p>
      <div className="system-uses">
        <Column title={`Uses ${name}`} names={uses.usedBy} none="Nothing">
          {uses.through.length > 0 ? (
            <More label={`Through them: ${uses.through.length}`}>
              <PartLinks names={uses.through} />
            </More>
          ) : null}
        </Column>
        <p className="osq-card system-this">
          <b>{name}</b>
        </p>
        <Column title={`What ${name} uses`} names={uses.uses} none="Nothing" />
      </div>
    </>
  );
}

function Work({ open }: Pick<PartFacts, 'open'>): ReactElement | null {
  if (open.length === 0) return null;
  return (
    <section>
      <h3 className="osq-heading">Work going on here</h3>
      {open.map((change) => (
        <div key={change.id} className="osq-item">
          <a href={routeToHash({ name: 'change', folderKey: change.id })}>
            <b>{change.title}</b>
            <small>
              <ChangeMark change={change} /> {change.status}
            </small>
          </a>
        </div>
      ))}
    </section>
  );
}

function Size({ figures, gaps }: Pick<PartFacts, 'figures' | 'gaps'>): ReactElement {
  return (
    <section className="osq-stack tight">
      <h3 className="osq-heading">Size and trouble</h3>
      <Figures items={figures} />
      {gaps.length > 0 ? (
        <More label={`Scenarios no test names: ${gaps.length}`}>
          <p className="osq-note">A test may still cover one without naming it.</p>
          <ul className="osq-list">
            {gaps.map(({ requirement, scenario }) => (
              <li key={`${requirement}/${scenario}`}>
                {scenario}
                <small className="osq-note"> {requirement}</small>
              </li>
            ))}
          </ul>
        </More>
      ) : null}
    </section>
  );
}

function usesText(links: LinksDocument | null | undefined): string {
  if (links === undefined) return 'On its way.';
  if (links === null) return 'This server cannot tell which parts use each other.';
  return 'osq cannot tell which parts use this one. It reads that from Rust crates only.';
}

/**
 * One part of the system: what could break when it changes, how work on it
 * went, what goes on there now and what no test names.
 *
 * @scenario web-inspection: Page of a part
 * @adr 020
 * @adr 036
 */
export function PartView({ site, graph, links, name }: PartViewProps): ReactElement {
  const page = site.capabilities.find((entry) => entry.name === name);
  const back = (
    <a className="system-link" href={routeToHash(SYSTEM_ROUTE)}>
      All parts
    </a>
  );
  if (page === undefined) {
    return (
      <section className="view osq">
        {back}
        <p className="osq-text">No such part.</p>
      </section>
    );
  }
  const uses = links ? partUses(links, name) : null;
  const { figures, open, gaps } = partFacts(page, graph);
  return (
    <section className="view osq osq-stack" aria-labelledby="part-title">
      <div>
        {back}
        <h2 id="part-title" className="osq-title">
          {name}
        </h2>
        <Prose>{page.purpose}</Prose>
        <a
          className="system-link"
          href={routeToHash({ name: 'docs-capability', capability: name })}
        >
          Everything it must do, and why
        </a>
      </div>
      <Work open={open} />
      <section className="osq-stack tight">
        <h3 className="osq-heading">What could break</h3>
        {uses === null ? (
          <p className="osq-text">{usesText(links)}</p>
        ) : (
          <Uses name={name} uses={uses} />
        )}
      </section>
      <Size figures={figures} gaps={gaps} />
    </section>
  );
}
