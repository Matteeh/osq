import type { ReactElement } from 'react';
import { More, Notice, Pill } from '../../../design/react/basics.js';
import { plainWords } from '../../../design/react/prose-model.js';
import { Prose } from '../../../design/react/prose.js';
import { routeToHash } from '../router.js';
import type { DecisionDoc } from './docs-model.js';
import { DocsBack } from './parts.js';

export interface DocsAdrProps {
  readonly page: DecisionDoc;
}

/** The capabilities a decision is for. A long list opens on a press. */
function AppliesTo({ names }: { readonly names: readonly string[] }): ReactElement | null {
  if (names.length === 0) return null;
  const list = (
    <ul className="docs-names">
      {names.map((name) => (
        <li key={name}>
          <a href={routeToHash({ name: 'docs-capability', capability: name })}>{name}</a>
        </li>
      ))}
    </ul>
  );
  return (
    <More
      label={`Applies to ${names.length === 1 ? '1 capability' : `${names.length} capabilities`}`}
    >
      {list}
    </More>
  );
}

/**
 * One decision: whether it is in force, the rule it sets, what it applies to and
 * the whole text, drawn to be read.
 *
 * @scenario web-inspection: Decision page
 * @adr 020
 * @adr 036
 */
export function DocsAdr({ page }: DocsAdrProps): ReactElement {
  return (
    <section className="view osq osq-stack" aria-labelledby="docs-adr-title">
      <div>
        <DocsBack />
        <h2 id="docs-adr-title" className="osq-title">
          {page.title}
        </h2>
      </div>
      <div className="osq-row">
        <span className="osq-note">{`Decision ${page.number}`}</span>
        <Pill tone={page.status === 'accepted' ? 'green' : 'neutral'}>{page.status}</Pill>
        {page.supersededBy === null ? null : (
          <a
            className="docs-back"
            href={routeToHash({ name: 'docs-adr', number: page.supersededBy })}
          >
            {`Replaced by ${page.supersededBy}`}
          </a>
        )}
      </div>
      {page.rule === '' ? null : (
        <Notice tone="accent" title="The rule">
          {plainWords(page.rule)}
        </Notice>
      )}
      <AppliesTo names={page.capabilities} />
      <Prose>{page.body}</Prose>
    </section>
  );
}
