import { useCallback, useEffect, useState } from 'react';
import type { WebAction, WebActionResult, WebActionsDocument } from '../contracts.js';
import type { ActionClient, WebActionInput } from './actions-client.js';
import { approveInput } from './notice-state.js';
import type { PlannerMessage } from './talk-model.js';

/** The retry buttons of the task list, from the same loaded actions. */
export interface TaskRetry {
  /** The task numbers a human may retry, in action order. */
  readonly targets: readonly string[];
  /** True while one tap runs; every retry button is disabled. */
  readonly pending: boolean;
  readonly onRetry: (target: string) => void;
}

/** Everything the change view needs from its loaded actions. */
export interface ChangeActionsState {
  /** The loaded actions, or null before the first load and without a client. */
  readonly document: WebActionsDocument | null;
  readonly pending: boolean;
  readonly result: WebActionResult | null;
  /** What the last tap was. */
  readonly verb: WebAction['verb'] | null;
  /** Put the last answer away. */
  readonly clearResult: () => void;
  readonly reason: string;
  readonly setReason: (reason: string) => void;
  /** Run one action: post it, show the answer, then load the actions again. Notes go to the planner. */
  readonly run: (action: WebAction, notes?: string) => void;
  /** What was said about the plan, or null when the server keeps no conversation. */
  readonly talk: readonly PlannerMessage[] | null;
  /** The task list's retry controls, derived from the same loaded document. */
  readonly retry: TaskRetry;
}

/**
 * The request body for one tap, without the selector the client adds.
 *
 * @scenario web-inspection: Message sent
 * @adr 019
 */
export function requestFor(
  action: WebAction,
  reason: string,
  opened: readonly string[] | undefined,
  notes?: string,
): WebActionInput {
  switch (action.verb) {
    case 'reject':
      return { verb: 'reject', reason };
    case 'retry':
      return { verb: 'retry', target: action.target ?? '' };
    case 'approve':
      return approveInput(opened);
    case 'land':
      return { verb: 'land' };
    case 'plan':
      return notes === undefined ? { verb: 'plan' } : { verb: 'plan', notes };
  }
}

/** A result standing in for a client failure the view can render like any other. */
function failureResult(cause: unknown): WebActionResult {
  return {
    exitCode: 1,
    stdout: '',
    stderr: '',
    error: { message: cause instanceof Error ? cause.message : String(cause), next: null },
  };
}

/** A client that reads no conversation has none. */
const talkOf = (client: ActionClient, selector: string) =>
  client.talk?.(selector) ?? Promise.resolve(null);

function taskTargets(document: WebActionsDocument | null): string[] {
  if (document === null) return [];
  const targets: string[] = [];
  for (const action of document.actions) {
    if (action.verb !== 'retry' || action.target === null) continue;
    if (action.target === 'change') continue;
    targets.push(action.target);
  }
  return targets;
}

/**
 * Owns the change view's action state: load on mount and on every fresh
 * document, run one tap through the client, then show the answer and load
 * again. A static export passes no client, so it loads nothing and every
 * action affordance stays hidden.
 *
 * @scenario web-inspection: Buttons for each state
 * @scenario web-inspection: Result after a tap
 * @scenario web-inspection: Static export has no buttons
 * @scenario web-inspection: Menu entries
 * @adr 013
 * @adr 019
 */
export function useChangeActions(
  selector: string,
  asOf: string,
  client: ActionClient | undefined,
  opened: readonly string[] | undefined,
): ChangeActionsState {
  const [document, setDocument] = useState<WebActionsDocument | null>(null);
  const [pending, setPending] = useState(false);
  const [result, setResult] = useState<WebActionResult | null>(null);
  const [verb, setVerb] = useState<WebAction['verb'] | null>(null);
  const [reason, setReason] = useState('');
  const [talk, setTalk] = useState<readonly PlannerMessage[] | null>(null);

  // biome-ignore lint/correctness/useExhaustiveDependencies: a fresh change document reloads the actions
  useEffect(() => {
    if (client === undefined) return;
    let active = true;
    void client.load(selector).then(
      (loaded) => {
        if (active) setDocument(loaded);
      },
      () => {
        if (active) setDocument(null);
      },
    );
    void talkOf(client, selector).then((messages) => {
      if (active) setTalk(messages);
    });
    return () => {
      active = false;
    };
  }, [client, selector, asOf]);

  const run = useCallback(
    (action: WebAction, notes?: string): void => {
      if (client === undefined || document === null || pending) return;
      setPending(true);
      setVerb(action.verb);
      setResult(null);
      void client
        .run(selector, document.token, requestFor(action, reason, opened, notes))
        .then(
          // A message that arrived shows in the talk, so it needs no answer of its own.
          (answer) => setResult(notes !== undefined && answer.exitCode === 0 ? null : answer),
          (cause) => setResult(failureResult(cause)),
        )
        .then(() => Promise.all([client.load(selector), talkOf(client, selector)]))
        .then(
          ([loaded, messages]) => {
            setDocument(loaded);
            setTalk(messages);
            setPending(false);
          },
          () => setPending(false),
        );
    },
    [client, document, opened, pending, reason, selector],
  );

  const retry: TaskRetry = {
    targets: taskTargets(document),
    pending,
    onRetry: (target: string) => run({ verb: 'retry', command: '', target }),
  };

  const clearResult = useCallback(() => setResult(null), []);

  return { document, pending, result, verb, clearResult, reason, setReason, run, talk, retry };
}
