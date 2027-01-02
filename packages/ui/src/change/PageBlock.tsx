import type { ReactElement, ReactNode } from 'react';
import { More, Notice, Raw } from '../../../design/react/basics.js';
import { Progress } from '../../../design/react/change.js';
import type { ApprovalFlag, WebChange } from '../contracts.js';
import { HandoffBlock, type HandoffStart } from './HandoffBlock.js';
import { NoticePanel } from './NoticePanel.js';
import { diffLine, landHeadline, landLine, landTone } from './land-model.js';
import { needWords } from './need-model.js';
import { extraFlags } from './notice-state.js';
import type { ChangePage } from './page-model.js';
import { haltFacts, landedLine, planningLine, progressLine } from './page-model.js';
import { taskStep } from './state-model.js';
import { reasonWords } from './task-model.js';

export interface PageBlockProps {
  readonly change: WebChange;
  readonly page: ChangePage;
  readonly onOpenNotice: (id: string) => void;
  /** The Start planning button, when the change's actions hold a plan. */
  readonly start?: HandoffStart | null;
  /** `planRunLine(change)`: the last planner run's outcome, or null. */
  readonly outcome?: string | null;
  /** The change view's render time, for the planning line. */
  readonly now?: number;
}

/** The next step's detail with its first letter in capitals. */
function capitalize(text: string): string {
  return text.charAt(0).toUpperCase() + text.slice(1);
}

function Paths({
  label,
  paths,
}: { readonly label: string; readonly paths: readonly string[] }): ReactElement | null {
  if (paths.length === 0) return null;
  return (
    <>
      <p className="osq-note">{label}</p>
      <Raw code>{paths.join('\n')}</Raw>
    </>
  );
}

/** What the approval digest flags. All of it shows, since not every flag is also a notice. */
function Flags({ flags }: { readonly flags: readonly ApprovalFlag[] }): ReactElement | null {
  if (flags.length === 0) return null;
  return (
    <>
      <h3 className="osq-subheading">Worth checking</h3>
      <ul className="osq-list">
        {flags.map((flag) => (
          <li key={`${flag.id}:${flag.label}:${flag.excerpt}`}>
            <b>{flag.label}</b> {flag.excerpt}
          </li>
        ))}
      </ul>
    </>
  );
}

function Working({ change }: { readonly change: WebChange }): ReactElement {
  const running = change.tasks.find((task) => task.state === 'running');
  const detail = change.nextStep?.state === 'blocked' ? change.nextStep.detail : null;
  return (
    <>
      <b>{progressLine(change)}</b>
      <Progress steps={change.tasks.map((task) => taskStep(task.state))} />
      {detail === null ? null : <p className="osq-text">{capitalize(detail)}</p>}
      {running === undefined ? null : <p className="osq-text">{running.title}</p>}
      <p className="osq-note">Nothing for you to do. The inbox shows it when it needs you.</p>
    </>
  );
}

function Halt({ change }: { readonly change: WebChange }): ReactElement {
  const facts = haltFacts(change);
  const stopped = change.tasks.find((task) => task.state === 'dead' || task.state === 'regressed');
  return (
    <>
      <Notice tone="red" title={facts.heading}>
        {reasonWords(facts.reason)}
      </Notice>
      {stopped?.result ? (
        <More label="What the agent reported">
          <Raw>{stopped.result}</Raw>
        </More>
      ) : null}
      <Paths label="Files it touched" paths={facts.touched} />
    </>
  );
}

function blockContent(props: PageBlockProps): ReactNode {
  const { change, page, onOpenNotice, start = null, outcome = null, now = Date.now() } = props;
  switch (page.state) {
    case 'unplanned':
      return change.planHandoff ? (
        <HandoffBlock handoff={change.planHandoff} start={start} outcome={outcome} />
      ) : null;
    case 'planning':
      return (
        <>
          <b>{planningLine(change, now)}</b>
          <p className="osq-note">The plan comes back here when it lints clean.</p>
        </>
      );
    case 'ready-for-approval':
    case 'unknown': {
      const review = change.review;
      if (!review) return null;
      const flags = extraFlags(review);
      const need = needWords(review.need);
      if (!review.notices && flags.length === 0 && need === null) return null;
      return (
        <>
          {need === null ? null : (
            <Notice tone={need.tone} title={need.title}>
              {need.why}
            </Notice>
          )}
          {review.notices ? <NoticePanel notices={review.notices} onOpen={onOpenNotice} /> : null}
          <Flags flags={flags} />
        </>
      );
    }
    case 'running':
    case 'blocked':
      return <Working change={change} />;
    case 'dead':
      return <Halt change={change} />;
    case 'revised':
      return (
        <>
          <Notice tone="accent" title="Revised plan ready">
            The automatic planner changed the plan, and it lints clean.
          </Notice>
          <Paths label="Changed" paths={change.autoSteer?.changed ?? []} />
        </>
      );
    case 'archived':
    case 'landed':
      return <Landing change={change} landed={page.state === 'landed'} />;
    case 'rejected': {
      const reason = change.rejection?.reason ?? null;
      return <b>{reason === null ? 'Rejected' : `Rejected: ${reason}`}</b>;
    }
    default:
      return null;
  }
}

function Landing({
  change,
  landed,
}: { readonly change: WebChange; readonly landed: boolean }): ReactElement | null {
  const land = change.land ?? null;
  const size = land === null ? null : diffLine(land);
  if (land === null && !landed) return null;
  return (
    <>
      {landed || land === null ? (
        <Notice tone="green" title="Landed">
          {landedLine(change)}
        </Notice>
      ) : (
        <Notice tone={landTone(land)} title={landLine(land)}>
          {landHeadline(land)}
        </Notice>
      )}
      {size === null ? null : <p className="osq-note">{size}</p>}
    </>
  );
}

/**
 * The one block under the title: what the change needs now, chosen by the
 * model's state.
 *
 * @scenario web-inspection: Block for each state
 * @scenario web-inspection: Flags before approving
 * @scenario web-inspection: Planning top block
 * @scenario web-inspection: How much review before approving
 * @adr 013
 * @adr 019
 * @adr 036
 */
export function PageBlock(props: PageBlockProps): ReactElement | null {
  const content = blockContent(props);
  if (content === null) return null;
  return (
    <section className="osq-card osq-stack tight" aria-label="What it needs now">
      {content}
    </section>
  );
}
