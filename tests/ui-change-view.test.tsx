import assert from 'node:assert/strict';
import { scenario } from '@matteeh/osq/testing';
import { renderToStaticMarkup } from 'react-dom/server';
import type { TaskItem } from '../packages/design/react/index.js';
import { RejectForm, menuEntries } from '../packages/ui/src/change/ActionMenu.js';
import { ChangeView } from '../packages/ui/src/change/ChangeView.js';
import { type ClipboardLike, copyText } from '../packages/ui/src/change/HandoffBlock.js';
import { NoticePanel } from '../packages/ui/src/change/NoticePanel.js';
import { ActionResult, PageActions } from '../packages/ui/src/change/PageActions.js';
import { PageBlock } from '../packages/ui/src/change/PageBlock.js';
import { TaskRows } from '../packages/ui/src/change/TaskRows.js';
import {
  approveInput,
  extraFlags,
  unopenedRedLabels,
} from '../packages/ui/src/change/notice-state.js';
import { changePage } from '../packages/ui/src/change/page-model.js';
import { reasonWords, taskItem } from '../packages/ui/src/change/task-model.js';
import type { WebActionResult, WebChange } from '../packages/ui/src/contracts.js';
import {
  actionsDoc,
  buttonsOf,
  cells,
  inOrder,
  landView,
  next,
  plainText,
  textOf,
  webChange,
  webReview,
  webTask,
} from './ui-change-support.js';

const no = (): void => {};
const HANDOFF = { text: 'You are the planner.', promptReady: true };
const done = { state: 'done', attempts: 1 } as const;
const passedTwice = [webTask('1', 'One', done), webTask('2', 'Two', done)];

/** Tasks 1 done, 2 as given, 3 waiting. */
const three = (second: Parameters<typeof webTask>[2] = {}) => [
  webTask('1', 'One', done),
  webTask('2', 'Two', second),
  webTask('3', 'Three'),
];

const renderView = (change: WebChange): string =>
  renderToStaticMarkup(<ChangeView change={change} />);

/** The labels of the page's details, each with whether it starts open. */
const details = (html: string): string[] =>
  [...html.matchAll(/<details class="osq-more"( open="")?><summary>([^<]+)/g)]
    .filter((match) => !/^Task \d+ details$/.test(match[2] ?? ''))
    .map((match) => `${match[2]}${match[1] ? ' (open)' : ''}`);

scenario('web-inspection', 'Page in order', { covers: renderView }, async ({ run, then }) => {
  const change = webChange({
    ...next('ready-for-approval'),
    brief: 'Brief body.',
    review: webReview(),
    tasks: [webTask('1', 'One'), webTask('2', 'Two')],
  });
  const html = run(change);
  await then(
    'these appear in this order: `424`, `Waiting for you`, the title, `2 tasks`, `Notices`, `Brief`, `Plan`, `Spec changes · 1`, `Tasks · 0 of 2 done`, `Approval digest`, `About this change`',
    () => {
      inOrder(plainText(html), [
        '424',
        'Waiting for you',
        'Demo change',
        '2 tasks',
        'Notices',
        'Brief',
        'Plan',
        'Spec changes · 1',
        'Tasks · 0 of 2 done',
        'Approval digest',
        'About this change',
      ]);
      assert.match(html, /<h2 id="change-view-title" class="osq-title">Demo change<\/h2>/);
    },
  );
  await then(
    'no detail is open, and the same change while running has only `Tasks · 0 of 2 done` open',
    () => {
      assert.deepEqual(
        details(html).filter((label) => label.endsWith('(open)')),
        [],
      );
      const running = run({ ...change, ...next('running') });
      assert.deepEqual(
        details(running).filter((label) => label.endsWith('(open)')),
        ['Tasks · 0 of 2 done (open)'],
      );
    },
  );
});

const failed = {
  state: 'dead',
  reason: 'verify_red',
  attempts: 1,
  result: '## Changed\n\nTouched: src/a.ts',
};

/** One document for each `state` cell of "Block for each state", by its first code span. */
const BLOCKS: Readonly<Record<string, Partial<WebChange>>> = {
  unplanned: { ...next('unplanned'), planHandoff: HANDOFF },
  'ready-for-approval': { ...next('ready-for-approval'), review: webReview() },
  running: {
    ...next('running'),
    tasks: three({ state: 'running', runningElapsedSeconds: 42 }),
  },
  blocked: { ...next('blocked', 'waiting for 001-a'), tasks: three() },
  dead: { ...next('dead'), tasks: three(failed) },
  revised: {
    ...next('dead'),
    tasks: three(failed),
    autoSteer: { outcome: 'ready', changed: ['tasks/2.md'] },
  },
  archived: { ...next('archived'), location: 'archived', tasks: passedTwice, land: landView() },
  landed: {
    ...next('landed'),
    location: 'archived',
    tasks: passedTwice,
    land: landView({ landed: true }),
  },
  rejected: {
    location: 'rejected',
    rejection: { reason: 'superseded', timestamp: '2026-03-01T00:00:00.000Z' },
  },
};

function blockText(change: WebChange): string {
  return textOf(<PageBlock change={change} page={changePage(change)} onOpenNotice={no} />);
}

scenario('web-inspection', 'Block for each state', { covers: blockText }, async ({ run, each }) => {
  await each('its block holds these texts:', (row) => {
    const overrides = BLOCKS[cells(row.state)[0] ?? ''];
    assert.ok(overrides, row.state);
    const text = run(webChange(overrides));
    for (const part of cells(row['block holds']))
      assert.ok(text.includes(part), `${part}: ${text}`);
  });
});

function barButtons(change: WebChange, actions: readonly string[] | null): string[] {
  const html = renderToStaticMarkup(
    <PageActions
      page={changePage(change)}
      id={change.id}
      document={actions === null ? null : actionsDoc(actions)}
      canPlan={Boolean(change.planHandoff)}
      onRun={no}
    />,
  );
  const main = /<button[^>]*class="osq-btn primary"/g;
  assert.ok((html.match(main) ?? []).length <= 1, 'one main button at most');
  return buttonsOf(html).map((button) => button.words);
}

scenario(
  'web-inspection',
  'Buttons for each state',
  { covers: barButtons },
  async ({ run, each }) => {
    await each('its main and second button are:', (row) => {
      const change = webChange({ ...BLOCKS[cells(row.state)[0] ?? ''], planHandoff: HANDOFF });
      const actions = row.actions === 'not loaded' ? null : cells(row.actions);
      assert.deepEqual(run(change, actions), [...cells(row.main), ...cells(row.second)]);
    });
  },
);

scenario('web-inspection', 'Menu entries', { covers: menuEntries }, async ({ run, each }) => {
  await each('the menu offers:', (row) =>
    assert.deepEqual(
      run(actionsDoc(cells(row.actions))).map((entry) => entry.label),
      cells(row.menu),
    ),
  );
});

function rejectButton(reason: string) {
  const html = renderToStaticMarkup(
    <RejectForm pending={false} reason={reason} onReasonChange={no} onReject={no} />,
  );
  assert.match(html, /<label for="[^"]+">Reason<\/label>/);
  return buttonsOf(html);
}

scenario(
  'web-inspection',
  'Reject waits for a reason',
  { covers: rejectButton },
  async ({ run, then }) => {
    const empty = run('');
    const filled = run('because');
    await then('its `Reject` button is disabled for the first and enabled for the second', () => {
      assert.deepEqual(empty, [{ words: 'Reject', disabled: true }]);
      assert.deepEqual(filled, [{ words: 'Reject', disabled: false }]);
    });
  },
);

function retryButtons(pending: boolean) {
  const retry = { targets: ['2'], pending, onRetry: no };
  const html = renderToStaticMarkup(<TaskRows tasks={three(failed)} retry={retry} />);
  const second = html.slice(html.indexOf('2. Two'), html.indexOf('3. Three'));
  assert.deepEqual(buttonsOf(second), buttonsOf(html), 'it is beside its task');
  return buttonsOf(html);
}

scenario(
  'web-inspection',
  'Retry beside its task',
  { covers: retryButtons },
  async ({ run, then }) => {
    const idle = run(false);
    const pending = run(true);
    await then(
      'task 2 has the only `Retry task 2` button, and it is disabled while an action is pending',
      () => {
        assert.deepEqual(idle, [{ words: 'Retry task 2', disabled: false }]);
        assert.deepEqual(pending, [{ words: 'Retry task 2', disabled: true }]);
      },
    );
  },
);

const answer = (result: WebActionResult): string => textOf(<ActionResult result={result} />);

scenario('web-inspection', 'Result after a tap', { covers: answer }, async ({ run, then }) => {
  const text = run({
    exitCode: 1,
    stdout: 'printed this',
    stderr: 'and this',
    error: { message: 'Error approving 001', next: 'osq retry 001 2' },
  });
  await then('the view shows the exit code, the message, and `Next: osq retry 001 2`', () =>
    inOrder(text, [
      'Error approving 001',
      'Next: osq retry 001 2',
      'Exit code 1',
      'printed this',
      'and this',
    ]),
  );
});

scenario(
  'web-inspection',
  'Static export has no buttons',
  { covers: renderView },
  async ({ run, then }) => {
    const fetched: unknown[] = [];
    const original = globalThis.fetch;
    globalThis.fetch = ((input: unknown) => {
      fetched.push(input);
      throw new Error('no request expected');
    }) as typeof globalThis.fetch;
    try {
      const html = run(webChange({ ...next('ready-for-approval'), review: webReview() }));
      await then('it shows no action button and makes no actions request', () => {
        assert.deepEqual(buttonsOf(html), []);
        assert.equal(html.includes('More actions'), false);
        assert.deepEqual(fetched, []);
      });
    } finally {
      globalThis.fetch = original;
    }
  },
);

const noticeText = (review = webReview()): string => {
  assert.ok(review.notices);
  return textOf(<NoticePanel notices={review.notices} onOpen={no} />);
};

scenario('web-inspection', 'Quiet notices', { covers: noticeText }, async ({ run, then }) => {
  const text = run();
  await then(
    'the notices read `Nothing unusual` and show the grey notice with the words `Good to know`',
    () => inOrder(text, ['Nothing unusual', 'Good to know', 'new capability', 'beta']),
  );
});

scenario(
  'web-inspection',
  'More notices than fit',
  { covers: noticeText },
  async ({ run, then }) => {
    const ids = [
      'rules_path',
      'removed_requirement',
      'adr_departure',
      'many_tasks',
      'large_scope',
      'package_json',
      'assumptions',
    ] as const;
    const text = run(
      webReview({
        notices: {
          maxShown: 5,
          unusual: true,
          notices: ids.map((id, index) => ({
            id,
            severity: 'amber',
            label: `notice ${index + 1}`,
            detail: 'x',
          })),
        },
      }),
    );
    await then('five items show and one line, `2 more`, opens to the other two', () =>
      inOrder(text, ['notice 1', 'notice 5', '2 more', 'notice 6', 'notice 7']),
    );
  },
);

const RED = webReview({
  notices: {
    maxShown: 5,
    unusual: true,
    notices: [
      { id: 'removed_requirement', severity: 'red', label: 'removes requirements', detail: 'x' },
      { id: 'new_capability', severity: 'grey', label: 'new capability', detail: 'y' },
    ],
  },
});

/** The bar of a red review after `opened` were opened. */
function approveBar(opened: readonly string[]) {
  assert.ok(RED.notices);
  const change = webChange({ ...next('ready-for-approval'), review: RED });
  const html = renderToStaticMarkup(
    <PageActions
      page={changePage(change)}
      id={424}
      document={actionsDoc(['approve'])}
      blockedBy={unopenedRedLabels(RED.notices, opened)}
      onRun={no}
    />,
  );
  return { buttons: buttonsOf(html), text: plainText(html) };
}

scenario(
  'web-inspection',
  'Red notice holds Approve',
  { covers: approveBar },
  async ({ run, then }) => {
    const before = run([]);
    const after = run(['removed_requirement']);
    await then('the Approve button is disabled and names `removes requirements`', () => {
      assert.deepEqual(before.buttons, [{ words: 'Approve 424', disabled: true }]);
      assert.ok(before.text.includes('Read these before you approve: removes requirements'));
    });
    await then(
      'once it is opened nothing holds the button, and a tap posts `{"verb":"approve","opened":["removed_requirement"]}`',
      () => {
        assert.deepEqual(after.buttons, [{ words: 'Approve 424', disabled: false }]);
        assert.equal(after.text.includes('Read these before you approve'), false);
        assert.equal(
          JSON.stringify(approveInput(['removed_requirement'])),
          '{"verb":"approve","opened":["removed_requirement"]}',
        );
      },
    );
  },
);

scenario(
  'web-inspection',
  'Flags before approving',
  { covers: extraFlags },
  async ({ run, then }) => {
    const review = webReview({
      notices: RED.notices,
      digest: {
        ...webReview().digest,
        flags: [
          { id: 'removed_requirement', label: 'removes 1 requirement', excerpt: 'Alpha' },
          { id: 'shared_file', label: 'two tasks share a file', excerpt: 'src/a.ts' },
        ],
      },
    });
    const flags = run(review);
    await then('only the `shared_file` flag is listed under `Worth checking`', () => {
      assert.deepEqual(
        flags.map((flag) => flag.id),
        ['shared_file'],
      );
      const text = blockText(webChange({ ...next('ready-for-approval'), review }));
      inOrder(text, ['Notices', 'Worth checking', 'two tasks share a file', 'src/a.ts']);
      assert.equal(text.includes('removes 1 requirement'), false);
    });
  },
);

scenario(
  'web-inspection',
  'Plan in reading order',
  { covers: renderView },
  async ({ run, then }) => {
    const html = run(webChange({ review: webReview(), tasks: [webTask('1', 'First task')] }));
    await then(
      'the headings appear in the order Goal, Non-goals, Surface, Decisions, Human steps, Contract, then the capability of its delta, then the tasks',
      () =>
        inOrder(html, [
          '>Goal</h3>',
          '>Non-goals</h3>',
          '>Surface</h3>',
          '>Decisions</h3>',
          '>Human steps</h3>',
          '>Contract</h3>',
          '>alpha</h3>',
          'First task',
        ]),
    );
  },
);

/** One task for each `case` cell of "Task lines", by its first words. */
const CASES: Readonly<Record<string, Parameters<typeof webTask>[2]>> = {
  never: {},
  running: { state: 'running', attempts: 1, runningElapsedSeconds: 750 },
  done: { ...done, duration: 12, cost: 0.5, costCoverage: { reported: 1, total: 1 } },
  dead: {
    state: 'dead',
    reason: 'timeout',
    attempts: 2,
    duration: 1300,
    cost: 1.2,
    costCoverage: { reported: 1, total: 2 },
  },
  regressed: { state: 'regressed', attempts: 1, costCoverage: { reported: 0, total: 1 } },
};

scenario('web-inspection', 'Task lines', { covers: taskItem }, async ({ run, each }) => {
  await each('its step and note are:', (row) => {
    const overrides = CASES[row.case.split(' ')[0] ?? ''];
    assert.ok(overrides, row.case);
    const item: TaskItem = run(webTask('2', 'Two', overrides));
    assert.equal(item.title, '2. Two');
    assert.deepEqual([item.state, item.note], [cells(row.step)[0], cells(row.note)[0]]);
  });
});

scenario(
  'web-inspection',
  'Stop reasons in words',
  { covers: reasonWords },
  async ({ run, each }) => {
    await each('it returns:', (row) =>
      assert.equal(run(cells(row.reason)[0] ?? ''), cells(row.words)[0]),
    );
  },
);

const unplanned = (promptReady: boolean): string =>
  renderView(
    webChange({
      ...next('unplanned'),
      planHandoff: { text: 'You are the planner for osq change 001-demo.\n', promptReady },
    }),
  );
const NO_PROMPT = 'This folder has no plan-prompt.md yet; run osq plan for this change first.';

scenario('web-inspection', 'Hand-off text', { covers: unplanned }, async ({ run, then }) => {
  const html = run(false);
  await then(
    'the hand-off block shows that text, the no-prompt line, and the `Copy hand-off` button',
    () => {
      assert.ok(html.includes('>You are the planner for osq change 001-demo.\n</pre>'));
      assert.ok(html.includes(NO_PROMPT));
      assert.deepEqual(buttonsOf(html), [{ words: 'Copy hand-off', disabled: false }]);
    },
  );
});

scenario('web-inspection', 'Prompt ready', { covers: unplanned }, async ({ run, then }) => {
  const html = run(true);
  await then('the hand-off block has no no-prompt line', () =>
    assert.equal(html.includes(NO_PROMPT), false),
  );
});

scenario('web-inspection', 'Copy outcome', { covers: copyText }, async ({ run, each }) => {
  await each('it resolves:', async (row) => {
    const received: string[] = [];
    const writes: ClipboardLike = { writeText: async (text) => received.push(text) };
    const rejects: ClipboardLike = { writeText: async () => Promise.reject(new Error('denied')) };
    const clipboard = row.Clipboard.includes('resolves')
      ? writes
      : row.Clipboard.includes('rejects')
        ? rejects
        : undefined;
    assert.equal(await run('block', clipboard), row.Result.startsWith('true'));
    assert.deepEqual(received, clipboard === writes ? ['block'] : []);
  });
});
