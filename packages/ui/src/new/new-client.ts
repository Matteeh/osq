import type { ActionClient, ActionFetch } from '../change/actions-client.js';

/** What a person writes to start a change. */
export interface Draft {
  readonly title: string;
  readonly brief: string;
}

export const EMPTY_DRAFT: Draft = { title: '', brief: '' };

/** Starts a change, then its planner, and gives the change's folder. */
export type StartChange = (draft: Draft) => Promise<string>;

const TOO_OLD =
  'This osq server cannot start a change. Update osq, or run osq plan "<name>" --brief <file>.';

/** One text member of an answer, or null. */
async function member(response: { json(): Promise<unknown> }, name: string) {
  const body: unknown = await response.json().catch(() => null);
  const value = (body as Record<string, unknown> | null)?.[name];
  return typeof value === 'string' ? value : null;
}

/**
 * Posts a draft to the server with the write token, then asks for the planner.
 * A planner that cannot start is no failure: the change is there, and its page
 * says what to do next.
 *
 * @scenario web-inspection: A change started from the form
 * @scenario web-inspection: A change that did not start
 * @adr 019
 * @adr 020
 */
export function createStartChange(
  fetch: ActionFetch,
  actions: ActionClient,
  base = '',
): StartChange {
  const url = `${base}/api/new-change`;
  const send = fetch;
  return async (draft) => {
    const ready = await send(url);
    if (ready.status === 404) throw new Error(TOO_OLD);
    const token = await member(ready, 'token');
    if (token === null) throw new Error(`The osq server answered ${ready.status}.`);
    const response = await send(url, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json', 'X-Osq-Token': token },
      body: JSON.stringify(draft),
    });
    if (response.status !== 200) {
      const reason = await member(response, 'error');
      throw new Error(reason ?? `The osq server answered ${response.status}.`);
    }
    const folder = await member(response, 'folder');
    if (folder === null) throw new Error('The osq server did not name the new change.');
    await startPlanner(actions, folder).catch(() => null);
    return folder;
  };
}

/** Taps `plan` when the new change offers it. */
async function startPlanner(actions: ActionClient, folder: string): Promise<void> {
  const document = await actions.load(folder);
  if (document?.actions.some((action) => action.verb === 'plan')) {
    await actions.run(folder, document.token, { verb: 'plan' });
  }
}

/**
 * Why a draft cannot be sent yet, or null when it can. An empty field says nothing.
 *
 * @scenario web-inspection: A draft that is ready
 * @adr 020
 */
export function draftState(draft: Draft): { ready: boolean; titleError?: string } {
  const title = draft.title.trim();
  if (title !== '' && !/[a-z]/i.test(title)) {
    return { ready: false, titleError: 'Use at least one letter from a to z.' };
  }
  return { ready: title !== '' && draft.brief.trim() !== '' };
}
