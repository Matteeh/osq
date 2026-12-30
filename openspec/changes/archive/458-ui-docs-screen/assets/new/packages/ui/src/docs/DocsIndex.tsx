import type { ReactElement } from 'react';
import { More } from '../../../design/react/basics.js';
import { TextField } from '../../../design/react/form.js';
import type { DocsSite } from '../contracts.js';
import { routeToHash } from '../router.js';
import { findDocs } from './docs-model.js';
import { DecisionRow, DocsRow } from './parts.js';

export interface DocsIndexProps {
  readonly site: DocsSite;
  /** Kept by the app, so it is still there when you come back from a page. */
  readonly find: string;
  readonly onFind: (find: string) => void;
}

/** This many requirements are listed; more words find fewer. */
const SHOWN = 30;

/**
 * The docs index: a field to find something, what osq knows about the software
 * by group, and the decisions in force with the newest first.
 *
 * @scenario web-inspection: Docs index in order
 * @adr 020
 * @adr 036
 */
export function DocsIndex({ site, find, onFind }: DocsIndexProps): ReactElement {
  const { groups, rules, decisions, replaced } = findDocs(site, find);
  const looking = find.trim() !== '';
  const nothing = [groups, rules, decisions, replaced].every((found) => found.length === 0);
  return (
    <section className="view osq osq-stack" aria-labelledby="docs-index-title">
      <h2 id="docs-index-title" className="osq-title">
        Docs
      </h2>
      <div className="docs-find">
        <TextField
          label="Find a capability, requirement or decision"
          type="search"
          value={find}
          onChange={(event) => onFind(event.currentTarget.value)}
        />
      </div>
      {nothing ? <p className="osq-text">Nothing has these words.</p> : null}
      {groups.map((group) => (
        <section key={group.name}>
          <h3 className="osq-heading">{group.name}</h3>
          <div className="docs-rows">
            {group.capabilities.map((page) => (
              <DocsRow
                key={page.name}
                href={routeToHash({ name: 'docs-capability', capability: page.name })}
                title={page.name}
                note={page.purpose}
              />
            ))}
          </div>
        </section>
      ))}
      {rules.length > 0 ? (
        <section>
          <h3 className="osq-heading">Requirements</h3>
          <div className="docs-rows">
            {rules.slice(0, SHOWN).map((rule) => (
              <DocsRow
                key={`${rule.capability}/${rule.name}`}
                href={routeToHash({ name: 'docs-capability', capability: rule.capability })}
                title={rule.name}
                note={rule.capability}
              />
            ))}
          </div>
          {rules.length > SHOWN ? (
            <p className="osq-note">{`${rules.length - SHOWN} more. Add a word to see fewer.`}</p>
          ) : null}
        </section>
      ) : null}
      {decisions.length > 0 ? (
        <section>
          <h3 className="osq-heading">Decisions</h3>
          <div className="docs-rows">
            {decisions.map((page) => (
              <DecisionRow key={page.number} page={page} />
            ))}
          </div>
        </section>
      ) : null}
      {replaced.length > 0 ? (
        <More key={`${looking}`} label={`Replaced decisions: ${replaced.length}`} open={looking}>
          <div className="docs-rows">
            {replaced.map((page) => (
              <DecisionRow key={page.number} page={page} />
            ))}
          </div>
        </More>
      ) : null}
    </section>
  );
}
