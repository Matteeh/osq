import { type FormEvent, type ReactElement, useState } from 'react';
import { Button, Notice } from '../../../design/react/basics.js';
import { TextArea } from '../../../design/react/form.js';
import { Talk } from '../../../design/react/talk.js';
import { type PlannerMessage, talkEntries } from './talk-model.js';

export interface PlannerTalkProps {
  /** What was said so far, or null when the server keeps no conversation. */
  readonly messages: readonly PlannerMessage[] | null;
  /** What the last planner run ended with, when that needs saying. */
  readonly outcome?: string | null;
  /** True while a planner runs for this change. */
  readonly working: boolean;
  /** True while a tap is on its way. */
  readonly pending: boolean;
  /** Sends one message, or null when no planner can start now. */
  readonly onSend: ((text: string) => void) | null;
}

/**
 * The conversation with the planner. Each message starts one planner run, which
 * is told what was said before, changes the plan and answers.
 *
 * @scenario web-inspection: Talk drawn
 * @scenario web-inspection: Planner at work
 * @scenario web-inspection: No talk
 * @adr 019
 * @adr 036
 */
export function PlannerTalk(props: PlannerTalkProps): ReactElement | null {
  const { messages, outcome = null, working, pending, onSend } = props;
  const [text, setText] = useState('');
  if (messages === null || (onSend === null && !working)) return null;
  const send = (event: FormEvent): void => {
    event.preventDefault();
    if (onSend === null || text.trim() === '') return;
    onSend(text.trim());
    setText('');
  };
  return (
    <section className="osq-card" aria-labelledby="planner-talk-title">
      <div className="osq-stack">
        <h3 id="planner-talk-title" className="osq-heading">
          Talk with the planner
        </h3>
        {messages.length === 0 ? null : (
          <Talk label="What was said" entries={talkEntries(messages)} />
        )}
        {outcome === null ? null : <Notice tone="amber" title={outcome} />}
        {working ? (
          <output className="osq-note">
            The planner is working. This can take a few minutes, and you can leave the page.
          </output>
        ) : null}
        {onSend === null ? null : (
          <form className="osq-stack tight" onSubmit={send}>
            <TextArea
              label="Your message"
              note="Say what you want, or what should be different. The planner changes the plan and answers here."
              rows={3}
              value={text}
              onChange={(event) => setText(event.currentTarget.value)}
            />
            <div className="osq-row">
              <Button type="submit" kind="primary" disabled={pending || text.trim() === ''}>
                Send
              </Button>
            </div>
          </form>
        )}
      </div>{' '}
    </section>
  );
}
