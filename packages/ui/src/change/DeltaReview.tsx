import type { ReactElement } from 'react';
import { Raw } from '../../../design/react/basics.js';
import type { WebDeltaCapability, WebDeltaRequirement } from '../contracts.js';

export interface DeltaReviewProps {
  readonly deltas: readonly WebDeltaCapability[];
}

/** The living side text for one requirement, worded for its operation. */
function livingText(requirement: WebDeltaRequirement): string {
  if (requirement.operation === 'added') return 'New requirement';
  if (requirement.living === null) return 'No living requirement matched.';
  if (requirement.operation === 'renamed' && requirement.from !== null) {
    return `Renamed from ${requirement.from}\n\n${requirement.living}`;
  }
  return requirement.living;
}

/** The proposed side text for one requirement, worded for its operation. */
function proposedText(requirement: WebDeltaRequirement): string {
  if (requirement.operation === 'removed') return 'Removed';
  return requirement.proposed ?? 'None';
}

function Side({ title, text }: { readonly title: string; readonly text: string }): ReactElement {
  return (
    <div>
      <p className="osq-note">{title}</p>
      <Raw code>{text}</Raw>
    </div>
  );
}

const WORD = { added: 'New', modified: 'Changed', removed: 'Removed', renamed: 'Renamed' } as const;

/** Every requirement the change writes, beside the living text it replaces. */
export function DeltaReview({ deltas }: DeltaReviewProps): ReactElement {
  return (
    <div className="osq-stack">
      {deltas.map((capability) => (
        <section key={capability.capability} className="osq-stack">
          <h3 className="osq-subheading">{capability.capability}</h3>
          {capability.requirements.map((requirement, index) => (
            <div key={`${requirement.operation}:${requirement.name}:${index}`}>
              <p className="osq-text">
                <b>{WORD[requirement.operation]}</b> {requirement.name}
              </p>
              <div className="delta-pair">
                <Side title="Now" text={livingText(requirement)} />
                <Side title="After this change" text={proposedText(requirement)} />
              </div>
            </div>
          ))}
        </section>
      ))}
    </div>
  );
}
