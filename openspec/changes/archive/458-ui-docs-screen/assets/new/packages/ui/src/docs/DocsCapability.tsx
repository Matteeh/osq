import type { ReactElement } from 'react';
import { useState } from 'react';
import { More } from '../../../design/react/basics.js';
import { TextField } from '../../../design/react/form.js';
import { Prose } from '../../../design/react/prose.js';
import { routeToHash } from '../router.js';
import { type CapabilityDoc, codeOf, findRules } from './docs-model.js';
import { DecisionRow, DocsBack, DocsRow } from './parts.js';

export interface DocsCapabilityProps {
  readonly page: CapabilityDoc;
}

type Rule = CapabilityDoc['requirements'][number];

/** A list this long gets a field to find something in it. */
const LONG = 10;

/** One scenario, and the code and tests that name it. */
function Scenario({
  page,
  rule,
  name,
}: {
  readonly page: CapabilityDoc;
  readonly rule: Rule;
  readonly name: string;
}): ReactElement {
  const code = codeOf(page, rule.name, name);
  return (
    <li>
      {name}
      {code?.functions.map((fn) => (
        <small key={`${fn.file}:${fn.line}`} className="osq-mono docs-code">
          {fn.name} {fn.file}:{fn.line}
        </small>
      ))}
      {code?.tests.map((test) => (
        <small key={test} className="osq-mono docs-code">
          test {test}
        </small>
      ))}
    </li>
  );
}

function Requirements({ page }: DocsCapabilityProps): ReactElement {
  const [find, setFind] = useState('');
  const shown = findRules(page, find);
  return (
    <section>
      <h3 className="osq-heading">{`Requirements: ${page.requirements.length}`}</h3>
      {page.requirements.length > LONG ? (
        <div className="docs-find">
          <TextField
            label="Find a requirement"
            type="search"
            value={find}
            onChange={(event) => setFind(event.currentTarget.value)}
          />
        </div>
      ) : null}
      {shown.length === 0 ? <p className="osq-text">Nothing has these words.</p> : null}
      {shown.map((rule) => (
        <More key={rule.name} label={rule.name}>
          <div className="osq-stack tight">
            <Prose>{rule.shall}</Prose>
            <h4 className="osq-subheading">Checked by</h4>
            <ul className="osq-list">
              {rule.scenarios.map((name) => (
                <Scenario key={name} page={page} rule={rule} name={name} />
              ))}
            </ul>
          </div>
        </More>
      ))}
    </section>
  );
}

/**
 * One capability: what it is for, the decisions behind it, its requirements with
 * the code that names them, the newest changes to it and the files it owns.
 *
 * @scenario web-inspection: Capability page
 * @adr 020
 * @adr 036
 */
export function DocsCapability({ page }: DocsCapabilityProps): ReactElement {
  return (
    <section className="view osq osq-stack" aria-labelledby="docs-capability-title">
      <div>
        <DocsBack />
        <h2 id="docs-capability-title" className="osq-title">
          {page.name}
        </h2>
        {page.group === null ? null : <p className="osq-note">{`Part of ${page.group}`}</p>}
      </div>
      <Prose>{page.purpose}</Prose>
      <Requirements page={page} />
      {page.decisions.length > 0 ? (
        <section>
          <h3 className="osq-heading">Decisions behind it</h3>
          <div className="docs-rows">
            {page.decisions.map((decision) => (
              <DecisionRow key={decision.number} page={decision} />
            ))}
          </div>
        </section>
      ) : null}
      {page.recentChanges.length > 0 ? (
        <section>
          <h3 className="osq-heading">Newest changes to it</h3>
          <div className="docs-rows">
            {page.recentChanges.map((change) => (
              <DocsRow
                key={change.folder}
                href={routeToHash({ name: 'change', folderKey: change.folder })}
                title={`${change.id} ${change.goal}`}
                note={change.archivedOn ?? undefined}
              />
            ))}
          </div>
        </section>
      ) : null}
      {page.ownership.length > 0 ? (
        <More label="Files it owns">
          <ul className="osq-list">
            {page.ownership.map((glob) => (
              <li key={glob} className="osq-mono">
                {glob}
              </li>
            ))}
          </ul>
        </More>
      ) : null}
    </section>
  );
}
