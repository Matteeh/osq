import type { ReactElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import type {
  LandGate,
  LandView,
  WebAction,
  WebActionsDocument,
  WebChange,
  WebReview,
} from '../packages/ui/src/contracts.js';
import type { WebTask } from '../src/core/web/web-data-types.js';

/** Documents for the change page tests, each valid on its own and overridden where a test cares. */

export function webTask(number: string, title: string, overrides: Partial<WebTask> = {}): WebTask {
  return {
    taskNumber: number,
    title,
    declaredScope: [],
    resolvedScope: [],
    acceptance: [],
    verify: 'node verify.cjs',
    state: 'pending',
    attempts: 0,
    reason: null,
    runningStart: null,
    runningElapsedSeconds: null,
    duration: null,
    cost: null,
    costCoverage: { reported: 0, total: 0 },
    recertifications: [],
    result: null,
    ...overrides,
  };
}

export function webChange(overrides: Partial<WebChange> = {}): WebChange {
  return {
    folderKey: '424-demo',
    id: 424,
    slug: '424-demo',
    title: 'Demo change',
    state: 'active',
    location: 'active',
    planner: null,
    brief: null,
    goal: 'The goal.',
    rejection: null,
    dependsOn: [],
    reads: [],
    writes: [],
    asOf: '2026-06-01T00:00:42.000Z',
    tasks: [],
    ...overrides,
  };
}

/** A next step in `state`, as the server sends it. */
export function next(
  state: NonNullable<WebChange['nextStep']>['state'],
  detail: string | null = null,
): Pick<WebChange, 'nextStep'> {
  return { nextStep: { state, command: null, detail } };
}

export function webReview(overrides: Partial<WebReview> = {}): WebReview {
  return {
    goal: 'The review goal.',
    nonGoals: 'The non-goals.',
    surface: 'The surface.',
    decisions: 'The decisions.',
    humanSteps: 'The human steps.',
    contract: 'The contract.',
    deltas: [
      {
        capability: 'alpha',
        requirements: [
          {
            operation: 'added',
            name: 'Alpha new',
            from: null,
            proposed: 'New text.',
            living: null,
          },
        ],
      },
    ],
    digest: {
      change: '424-demo',
      goal: 'Goal.',
      tasks: [],
      capabilities: [],
      decisions: [],
      humanSteps: '',
      beforeApproval: '',
      flags: [],
    },
    digestText: 'Digest body.',
    notices: {
      notices: [
        { id: 'new_capability', severity: 'grey', label: 'new capability', detail: 'beta' },
      ],
      maxShown: 5,
      unusual: false,
    },
    ...overrides,
  };
}

export function landGate(overrides: Partial<LandGate> = {}): LandGate {
  return {
    kind: 'task',
    task: '1',
    command: 'node verify.cjs',
    outcome: 'passed',
    exitCode: 0,
    durationSeconds: 3,
    timestamp: '2026-02-01T00:00:00.000Z',
    findings: null,
    ...overrides,
  };
}

export function landView(overrides: Partial<LandView> = {}): LandView {
  return {
    folderName: '424-demo',
    landed: false,
    defaultBranch: 'main',
    mainCommits: 3,
    gates: [landGate(), landGate({ task: '2' })],
    diff: { files: 4, added: 12, removed: 3 },
    capabilities: [],
    disclosures: [],
    halt: null,
    lastSync: null,
    lastSyncStop: null,
    ...overrides,
  };
}

/** `approve`, `retry 2` or `retry change` as the action the server offers. */
export function webAction(text: string): WebAction {
  const [verb, target] = text.split(' ');
  return { verb: verb as WebAction['verb'], command: '', target: target ?? null };
}

export function actionsDoc(actions: readonly string[]): WebActionsDocument {
  return { folderKey: '424-demo', token: 'tok', actions: actions.map(webAction), manual: [] };
}

/** What a reader sees: the markup without its tags, entities read. */
export function textOf(element: ReactElement): string {
  return plainText(renderToStaticMarkup(element));
}

export function plainText(html: string): string {
  return html
    .replace(/<[^>]+>/g, ' ')
    .replaceAll('&#x27;', "'")
    .replaceAll('&quot;', '"')
    .replaceAll('&lt;', '<')
    .replaceAll('&gt;', '>')
    .replaceAll('&amp;', '&')
    .replace(/\s+/g, ' ')
    .trim();
}

/** Each button's words, in order, with whether it is disabled. */
export function buttonsOf(html: string): { words: string; disabled: boolean }[] {
  return [...html.matchAll(/<button\b([^>]*)>([\s\S]*?)<\/button>/g)].map((match) => ({
    words: plainText(match[2] ?? ''),
    disabled: /\sdisabled=""/.test(match[1] ?? ''),
  }));
}

/** The code spans of a table cell, in order; `none` and `nothing` give none. */
export function cells(text: string): string[] {
  return [...text.matchAll(/`([^`]+)`/g)].map((match) => match[1] ?? '');
}

/** Fails with the text when `parts` do not appear in `text` in this order. */
export function inOrder(text: string, parts: readonly string[]): void {
  let from = 0;
  for (const part of parts) {
    const at = text.indexOf(part, from);
    if (at === -1) throw new Error(`"${part}" is missing or out of order in: ${text}`);
    from = at + part.length;
  }
}
