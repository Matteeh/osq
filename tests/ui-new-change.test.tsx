import assert from 'node:assert/strict';
import { scenario } from '@matteeh/osq/testing';
import { renderToStaticMarkup } from 'react-dom/server';
import { App, type AppProps } from '../packages/ui/src/app.js';
import { type ActionFetch, createActionClient } from '../packages/ui/src/change/actions-client.js';
import type { WebGraph } from '../packages/ui/src/contracts.js';
import { type EventSourceLike, createDashboardData } from '../packages/ui/src/data.js';
import {
  type Draft,
  EMPTY_DRAFT,
  NewChangeView,
  createStartChange,
} from '../packages/ui/src/new/index.js';
import { draftState } from '../packages/ui/src/new/new-client.js';

const DRAFT: Draft = { title: 'Dark mode', brief: 'I read at night.' };
const INBOX = { needsYou: [], running: [], landed: [] };
const words = (html: string): string => html.replace(/<[^>]*>/g, ' ').replace(/\s+/g, ' ');
const plain = (cell: string): string => cell.replaceAll('`', '');

function draw(props: Partial<AppProps> = {}): string {
  return renderToStaticMarkup(
    <App
      route={{ name: 'home' }}
      documents={{ report: null, graph: null, inbox: INBOX, change: null }}
      loading={false}
      error={null}
      onNavigate={() => {}}
      onRefresh={() => {}}
      startChange={async () => '001-a'}
      {...props}
    />,
  );
}

function drawForm(draft: Draft): string {
  return renderToStaticMarkup(
    <NewChangeView
      draft={draft}
      onDraft={() => {}}
      start={async () => '001-a'}
      onStarted={() => {}}
    />,
  );
}

const SUBMIT = /<button[^>]*type="submit"[^>]*>([^<]*)</;

scenario('web-inspection', 'New change button', { covers: draw }, async ({ run, then }) => {
  await then('the bar has a link `New change` to `#/new`', () => {
    assert.match(
      run(),
      /<header.*<a class="osq-btn primary" href="#\/new">New change<\/a>.*<\/header>/s,
    );
  });
  await then('the form itself and a static export have none', () => {
    assert.ok(!run({ route: { name: 'new' } }).includes('href="#/new"'));
    assert.ok(!run({ startChange: undefined }).includes('href="#/new"'));
  });
  await then('the form of a static export says it is for reading only', () =>
    assert.match(
      words(run({ route: { name: 'new' }, startChange: undefined })),
      /This copy of osq is for reading only\./,
    ),
  );
});

scenario('web-inspection', 'New change form', { covers: drawForm }, async ({ run, then }) => {
  await then('it has the fields `Name` and `What should be different?`', () => {
    const html = run(EMPTY_DRAFT);
    for (const [label, tag] of [
      ['Name', 'input'],
      ['What should be different\\?', 'textarea'],
    ]) {
      const id = new RegExp(`<label for="([^"]*)">${label}<`).exec(html)?.[1];
      assert.ok(id !== undefined, label);
      assert.match(html, new RegExp(`<${tag}[^>]* id="${id}"`));
    }
  });
  await then('`Start planning` is off while it is empty and on with the draft', () => {
    const off = SUBMIT.exec(run(EMPTY_DRAFT));
    const on = SUBMIT.exec(run(DRAFT));
    assert.equal(off?.[1], 'Start planning');
    assert.match(off?.[0] ?? '', /disabled/);
    assert.doesNotMatch(on?.[0] ?? '', /disabled/);
  });
  await then('the draft is in the fields', () => {
    assert.match(run(DRAFT), /value="Dark mode"/);
    assert.match(run(DRAFT), />I read at night\.<\/textarea>/);
  });
});

scenario(
  'web-inspection',
  'A draft that is ready',
  { covers: draftState },
  async ({ run, each }) => {
    await each('the form can be sent, or the name says why not:', (row) => {
      const state = run({ title: plain(row.name), brief: plain(row.text) });
      assert.equal(state.ready, row.ready === 'yes');
      assert.equal(state.titleError ?? '', plain(row.says));
    });
  },
);

/** A server that answers each `METHOD path` with a status and a body, and keeps what it got. */
function server(answers: Record<string, readonly [number, unknown]>) {
  const calls: string[] = [];
  const fetch: ActionFetch = async (input, init) => {
    const call = `${init?.method ?? 'GET'} ${input}`;
    calls.push(
      init?.body === undefined ? call : `${call} ${init.headers?.['X-Osq-Token']} ${init.body}`,
    );
    const [status, body] = answers[call] ?? [404, { error: 'not found' }];
    return { status, json: async () => body };
  };
  const start = (draft: Draft) =>
    createStartChange(fetch, createActionClient(fetch, '/p/box'), '/p/box')(draft);
  return { calls, start };
}

const PLAN = { verb: 'plan', command: 'osq plan 001 --run', target: null };
const actions = (list: readonly unknown[]) =>
  [200, { folderKey: '001-dark-mode', token: 'tap', actions: list, manual: [] }] as const;
const TOKEN = [200, { token: 'new' }] as const;
const STARTED = [200, { folder: '001-dark-mode' }] as const;

scenario(
  'web-inspection',
  'A change started from the form',
  { covers: server },
  async ({ run, then }) => {
    const sent = 'POST /p/box/api/new-change new {"title":"Dark mode","brief":"I read at night."}';
    const offered = run({
      'GET /p/box/api/new-change': TOKEN,
      'POST /p/box/api/new-change': STARTED,
      'GET /p/box/api/actions/001-dark-mode': actions([PLAN]),
      'POST /p/box/api/actions/001-dark-mode': [200, { exitCode: 0, stdout: '', stderr: '' }],
    });
    await then('it posts the draft with the token, taps `plan` and gives the folder', async () => {
      assert.equal(await offered.start(DRAFT), '001-dark-mode');
      assert.deepEqual(offered.calls, [
        'GET /p/box/api/new-change',
        sent,
        'GET /p/box/api/actions/001-dark-mode',
        'POST /p/box/api/actions/001-dark-mode tap {"verb":"plan"}',
      ]);
    });
    await then('without that action it taps nothing and gives the folder', async () => {
      const quiet = run({
        'GET /p/box/api/new-change': TOKEN,
        'POST /p/box/api/new-change': STARTED,
        'GET /p/box/api/actions/001-dark-mode': actions([]),
      });
      assert.equal(await quiet.start(DRAFT), '001-dark-mode');
      assert.equal(quiet.calls.length, 3);
    });
    await then('a planner that fails to start still gives the folder', async () => {
      const broken = run({
        'GET /p/box/api/new-change': TOKEN,
        'POST /p/box/api/new-change': STARTED,
        'GET /p/box/api/actions/001-dark-mode': [500, {}],
      });
      assert.equal(await broken.start(DRAFT), '001-dark-mode');
    });
  },
);

scenario(
  'web-inspection',
  'A change that did not start',
  { covers: server },
  async ({ run, then }) => {
    run({});
    const rejects = (answers: Parameters<typeof server>[0], message: string) =>
      assert.rejects(run(answers).start(DRAFT), { message });
    await then("the error is the server's text", () =>
      rejects(
        {
          'GET /p/box/api/new-change': TOKEN,
          'POST /p/box/api/new-change': [
            409,
            { error: 'change 003-dark-mode has this title already' },
          ],
        },
        'change 003-dark-mode has this title already',
      ),
    );
    await then('without a text it is the status', async () => {
      await rejects(
        { 'GET /p/box/api/new-change': TOKEN, 'POST /p/box/api/new-change': [502, null] },
        'The osq server answered 502.',
      );
      await rejects(
        { 'GET /p/box/api/new-change': [403, { error: 'request refused' }] },
        'The osq server answered 403.',
      );
      await rejects(
        { 'GET /p/box/api/new-change': TOKEN, 'POST /p/box/api/new-change': [200, {}] },
        'The osq server did not name the new change.',
      );
    });
    await then('a server without the route says to update osq', () =>
      rejects(
        {},
        'This osq server cannot start a change. Update osq, or run osq plan "<name>" --brief <file>.',
      ),
    );
  },
);

scenario('web-inspection', 'Home of a new project', { covers: draw }, async ({ run, then }) => {
  const graph = (changes: unknown[]) =>
    ({ capabilities: [], changes, edges: [] }) as unknown as WebGraph;
  const documents = { report: null, inbox: INBOX, change: null };
  await then('home says how a change starts', () =>
    assert.match(words(run({ documents: { ...documents, graph: graph([]) } })), /No changes yet/),
  );
  await then('before the changes are read it does not', () =>
    assert.ok(!run({ documents: { ...documents, graph: null } }).includes('No changes yet')),
  );
});

class Events implements EventSourceLike {
  static emit: () => void = () => {};
  addEventListener(_type: 'changed', listener: (event: { data: string }) => void): void {
    Events.emit = () => listener({ data: '{"ids":[]}' });
  }
  close(): void {}
}

scenario(
  'web-inspection',
  'An update while a change opens',
  { covers: createDashboardData },
  async ({ run, then }) => {
    const change = { folderKey: '001-a', id: 1, title: 'A', tasks: [], location: 'active' };
    const bodies: Record<string, unknown> = {
      '/api/report': { specs: {}, history: {}, tokens: {} },
      '/api/graph': { capabilities: [], changes: [], edges: [] },
      '/api/inbox': INBOX,
    };
    let release: () => void = () => {};
    const first = new Promise<void>((resolve) => {
      release = resolve;
    });
    let reads = 0;
    const data = run({
      inline: null,
      eventSource: Events,
      fetch: async (input) => {
        if (input !== '/api/changes/001-a') {
          return { ok: true, status: 200, json: async () => bodies[input] };
        }
        reads += 1;
        if (reads === 1) await first;
        return { ok: true, status: 200, json: async () => change };
      },
    });
    const opened = data.load({ name: 'change', folderKey: '001-a' });
    const updated = new Promise<void>((resolve) => {
      data.subscribe(() => resolve());
    });
    Events.emit();
    await updated;
    release();
    await then('the page has its change, whichever answer came first', async () => {
      assert.equal((await opened).change?.folderKey, '001-a');
    });
    data.close();
  },
);
