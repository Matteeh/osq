import type { ReactElement } from 'react';
import { Raw } from '../../../design/react/basics.js';
import type { WebReview } from '../contracts.js';

function Part({ title, text }: { readonly title: string; readonly text: string }): ReactElement {
  return (
    <section>
      <h3 className="osq-subheading">{title}</h3>
      {text.length > 0 ? <Raw>{text}</Raw> : <p className="osq-note">None</p>}
    </section>
  );
}

/**
 * The proposal's sections, as the planner wrote them.
 *
 * @scenario web-inspection: Plan in reading order
 */
export function ReviewPanel({ review }: { readonly review: WebReview }): ReactElement {
  return (
    <div className="osq-stack">
      <Part title="Goal" text={review.goal} />
      <Part title="Non-goals" text={review.nonGoals} />
      <Part title="Surface" text={review.surface} />
      <Part title="Decisions" text={review.decisions} />
      <Part title="Human steps" text={review.humanSteps} />
      <Part title="Contract" text={review.contract} />
    </div>
  );
}
