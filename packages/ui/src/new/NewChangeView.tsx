import { type FormEvent, type ReactElement, useState } from 'react';
import { Button, Notice } from '../../../design/react/basics.js';
import { TextArea, TextField } from '../../../design/react/form.js';
import { type Draft, type StartChange, draftState } from './new-client.js';

export interface NewChangeViewProps {
  /** Kept by the app, so it is still there when you look at another page first. */
  readonly draft: Draft;
  readonly onDraft: (draft: Draft) => void;
  /** Missing in a static export, which cannot write. */
  readonly start?: StartChange;
  /** Opens the new change. */
  readonly onStarted: (folder: string) => void;
}

/**
 * The form that starts a change: what it is called and what should be different.
 *
 * @scenario web-inspection: New change form
 * @adr 020
 * @adr 036
 */
export function NewChangeView(props: NewChangeViewProps): ReactElement {
  const { draft, onDraft, start, onStarted } = props;
  const [pending, setPending] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);
  const { ready, titleError } = draftState(draft);
  const send = (event: FormEvent): void => {
    event.preventDefault();
    if (start === undefined || pending || !ready) return;
    setPending(true);
    setProblem(null);
    start(draft).then(onStarted, (cause) => {
      setProblem(cause instanceof Error ? cause.message : String(cause));
      setPending(false);
    });
  };
  if (start === undefined) return <p className="osq-note">This copy of osq is for reading only.</p>;
  return (
    <form className="new-change osq-stack" onSubmit={send} aria-labelledby="new-change-title">
      <h2 id="new-change-title" className="osq-title">
        New change
      </h2>
      <p className="osq-text">
        Say what you want. The planner turns it into a plan, and nothing is built before you approve
        it.
      </p>
      <TextField
        label="Name"
        note="A few words, such as Sign in with a passkey."
        error={titleError}
        autoComplete="off"
        value={draft.title}
        onChange={(event) => onDraft({ ...draft, title: event.currentTarget.value })}
      />
      <TextArea
        label="What should be different?"
        note="Write it as you would tell a colleague: what you want, why, and what to leave alone."
        rows={9}
        value={draft.brief}
        onChange={(event) => onDraft({ ...draft, brief: event.currentTarget.value })}
      />
      {problem === null ? null : (
        <div role="alert">
          <Notice tone="red" title="The change did not start">
            {problem}
          </Notice>
        </div>
      )}
      <div className="osq-row">
        <Button type="submit" kind="primary" disabled={pending || !ready}>
          {pending ? 'Starting…' : 'Start planning'}
        </Button>
      </div>
    </form>
  );
}
