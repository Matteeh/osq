import type { ReactElement, ReactNode } from 'react';
import { More, Raw } from '../../../design/react/basics.js';
import type { WebChange } from '../contracts.js';
import { Recertifications } from './Recertifications.js';

function Part({
  title,
  children,
}: { readonly title: string; readonly children: ReactNode }): ReactElement {
  return (
    <section>
      <h4 className="osq-subheading">{title}</h4>
      {children}
    </section>
  );
}

function List({
  items,
  empty,
}: { readonly items: readonly string[]; readonly empty: string }): ReactElement {
  if (items.length === 0) return <p className="osq-note">{empty}</p>;
  return (
    <ul className="osq-list">
      {items.map((item) => (
        <li key={item}>{item}</li>
      ))}
    </ul>
  );
}

/**
 * Everything osq recorded about one task, as it was written: its scope, its
 * acceptance lines, its check, the times a human passed it again, and the
 * agent's report.
 *
 * @scenario web-inspection: Folded result evidence
 */
export function TaskEvidence({
  task,
}: { readonly task: WebChange['tasks'][number] }): ReactElement {
  const files = task.resolvedScope.map(
    (entry) => `${entry.relativePath} — ${entry.absolutePath === null ? 'not present' : 'present'}`,
  );
  return (
    <div className="osq-stack">
      <Part title="Acceptance lines">
        <List items={task.acceptance} empty="No acceptance lines." />
      </Part>
      <Part title="Declared scope">
        <List items={task.declaredScope} empty="No declared scope." />
      </Part>
      <Part title="Files in that scope">
        <List items={files} empty="No files in that scope." />
      </Part>
      <Part title="Verify command">
        <Raw code>{task.verify}</Raw>
      </Part>
      <Part title="Recertifications">
        <Recertifications rows={task.recertifications} />
      </Part>
      {task.result ? (
        <More label="The agent's report">
          <Raw code>{task.result}</Raw>
        </More>
      ) : (
        <p className="osq-note">No result recorded.</p>
      )}
    </div>
  );
}
