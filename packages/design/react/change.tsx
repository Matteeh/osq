import type { ReactNode } from 'react';
import { Icon, Mark, Pill, type Tone, cx } from './basics.js';

export type StepState = 'waiting' | 'running' | 'done' | 'failed';

/** What a change shows in a list. The server builds these words; the component only draws them. */
export interface ChangeSummary {
  id: string;
  number?: string;
  title: string;
  status: string;
  tone: Tone;
  live?: boolean;
  note: string;
  steps: readonly StepState[];
}

export function Progress({ steps }: { steps: readonly StepState[] }) {
  if (steps.length === 0) return null;
  const count = (state: StepState) => steps.filter((step) => step === state).length;
  const failed = count('failed') ? `, ${count('failed')} failed` : '';
  return (
    <span
      className="osq-progress"
      role="img"
      aria-label={`${count('done')} of ${steps.length} tasks done${failed}`}
    >
      {steps.map((step, index) => (
        // biome-ignore lint/suspicious/noArrayIndexKey: a step has no name, only its place
        <i key={index} className={step} />
      ))}
    </span>
  );
}

export interface TaskItem {
  title: string;
  state: StepState;
  note?: string;
  /** What belongs to the task: a button, or more to open. */
  more?: ReactNode;
}

/**
 * The tasks of a change, each with a step and what belongs to it.
 *
 * @scenario web-inspection: Shared pieces drawn
 * @adr 036
 */
export function TaskList({ tasks }: { tasks: readonly TaskItem[] }) {
  return (
    <ul className="osq-tasks">
      {tasks.map((task, index) => (
        // biome-ignore lint/suspicious/noArrayIndexKey: two tasks can share a title
        <li key={index} className={task.state}>
          <i>
            {task.state === 'done' && <Icon name="check" size="tiny" />}
            {task.state === 'failed' && <Icon name="cross" size="tiny" />}
          </i>
          <div>
            {task.title}
            <span className="osq-hidden">, {task.state}</span>
            {task.note && <p className="osq-note">{task.note}</p>}
            {task.more}
          </div>
        </li>
      ))}
    </ul>
  );
}

function ChangeText({ change }: { change: ChangeSummary }) {
  return (
    <>
      <span className="osq-row">
        {change.number && <span className="osq-mono">{change.number}</span>}
        <Pill tone={change.tone} live={change.live}>
          {change.status}
        </Pill>
      </span>
      <b>{change.title}</b>
      <small>{change.note}</small>
      <Progress steps={change.steps} />
    </>
  );
}

/** A place with its own address opens with a link, anything else with a button. */
type Open = { href: string; onOpen?: never } | { href?: never; onOpen: (id: string) => void };

type ChangeRowProps = Open & {
  change: ChangeSummary;
  /** The one thing to do about it, when it waits for a person. */
  action?: { label: string; primary?: boolean; run: (id: string) => void };
};

export function ChangeRow({ change, href, onOpen, action }: ChangeRowProps) {
  return (
    <div className="osq-item">
      {href === undefined ? (
        <button type="button" onClick={() => onOpen(change.id)}>
          <ChangeText change={change} />
        </button>
      ) : (
        <a href={href}>
          <ChangeText change={change} />
        </a>
      )}
      {action && (
        <button
          type="button"
          className={cx('osq-btn', action.primary && 'primary')}
          onClick={() => action.run(change.id)}
        >
          {action.label}
        </button>
      )}
    </div>
  );
}

/** `waitsForYou` puts the bar on its left side. */
export function ChangeCard({
  change,
  onOpen,
  waitsForYou,
}: { change: ChangeSummary; onOpen: (id: string) => void; waitsForYou?: boolean }) {
  return (
    <button
      type="button"
      className={cx(
        'osq-card',
        waitsForYou && 'you',
        waitsForYou && change.tone === 'red' && 'red',
      )}
      onClick={() => onOpen(change.id)}
    >
      <ChangeText change={change} />
    </button>
  );
}

export function ChangeMark({ change }: { change: ChangeSummary }) {
  return (
    <Mark tone={change.tone} live={change.live} state={change.status}>
      {change.number ?? 'new'}
    </Mark>
  );
}
