import { type Tone, cx } from './basics.js';

/** One change in the loop. The model builds these words; the component only draws them. */
export interface LoopChange {
  id: string;
  number?: string;
  title: string;
  /** What it is doing or waiting for, in words. */
  status: string;
  tone: Tone;
  href: string;
  /** It stands still until a person does something. */
  waits?: boolean;
}

export interface LoopStep {
  id: string;
  name: string;
  /** What happens in this step. */
  note: string;
  /** The step is a person's own tap. */
  yours?: boolean;
  /** Said instead of the note when too many changes wait here. */
  crowded?: string;
  /** How long this step usually takes, and what goes wrong on it. */
  pace?: string;
  changes: readonly LoopChange[];
}

const SHOWN = 2;

function LoopItem({ change }: { change: LoopChange }) {
  return (
    <a className={cx('osq-loop-item', change.tone !== 'neutral' && change.tone)} href={change.href}>
      <b>
        {change.number && `${change.number} `}
        {change.title}
      </b>
      <span>{change.status}</span>
    </a>
  );
}

function LoopBox({ step, moreHref }: { step: LoopStep; moreHref: string }) {
  const more = step.changes.length - SHOWN;
  return (
    <li className={cx('osq-loop-step', step.yours && 'yours', step.crowded && 'crowded')}>
      <div className="osq-loop-head">
        <h3 className="osq-subheading">{step.name}</h3>
        <span className="osq-loop-pile" aria-hidden="true">
          {step.changes.map((change) => (
            <i key={change.id} className={cx(change.tone, change.waits && 'waits')} />
          ))}
        </span>
      </div>
      <p className="osq-note">{step.crowded ?? step.note}</p>
      {step.pace && <p className="osq-loop-pace">{step.pace}</p>}
      {step.changes.slice(0, SHOWN).map((change) => (
        <LoopItem key={change.id} change={change} />
      ))}
      {more > 0 && (
        <a className="osq-loop-item more" href={moreHref}>
          <b>{more} more</b>
          <span>See all changes</span>
        </a>
      )}
    </li>
  );
}

/**
 * The loop every change goes round, with each open change on the step it is at.
 * Six steps make a ring on a wide box, and one column on a narrow one.
 *
 * @scenario web-inspection: Loop picture drawn
 * @adr 036
 */
export function LoopPicture({
  label,
  steps,
  moreHref,
}: { label: string; steps: readonly LoopStep[]; moreHref: string }) {
  return (
    <div className="osq-loop">
      <ol aria-label={label}>
        {steps.map((step) => (
          <LoopBox key={step.id} step={step} moreHref={moreHref} />
        ))}
      </ol>
      <p className="osq-note">
        Each small square is a change. A filled one waits for you, a hollow one does not.
      </p>
    </div>
  );
}
