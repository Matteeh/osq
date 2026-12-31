import assert from 'node:assert/strict';
import { scenario } from '@matteeh/osq/testing';
import { renderToStaticMarkup } from 'react-dom/server';
import { PlannerTalk, type PlannerTalkProps } from '../packages/ui/src/change/PlannerTalk.js';
import { createActionClient } from '../packages/ui/src/change/actions-client.js';
import type { PlannerMessage } from '../packages/ui/src/change/talk-model.js';
import { requestFor } from '../packages/ui/src/change/useChangeActions.js';

const words = (html: string): string => html.replace(/<[^>]*>/g, ' ').replace(/\s+/g, ' ');

const SAID: readonly PlannerMessage[] = [
  { from: 'person', text: 'Make it small', at: '2026-06-01T10:00:00.000Z' },
  { from: 'planner', text: 'It is **one task** now.', at: '2026-06-01T10:04:00.000Z' },
];

function draw(more: Partial<PlannerTalkProps> = {}): string {
  return renderToStaticMarkup(
    <PlannerTalk messages={SAID} working={false} pending={false} onSend={() => {}} {...more} />,
  );
}

scenario('web-inspection', 'Talk drawn', { covers: draw }, async ({ run, then }) => {
  const html = run();
  await then(
    'each message has its writer, `You` or `Planner`, its time and its text, in order',
    () =>
      assert.match(
        words(html),
        /You \d+ (?:May|Jun)(?: 2026)? \d\d:\d\d Make it small Planner \d+ (?:May|Jun)(?: 2026)? \d\d:\d\d It is one task now\./,
      ),
  );
  await then('what the planner wrote is drawn as written text', () =>
    assert.match(html, /<b>(<span>)?one task/),
  );
  await then(
    'below them is a field named `Your message`, with `Send` off until something is written',
    () => {
      const id = /<label for="([^"]*)">Your message</.exec(html)?.[1];
      assert.ok(id !== undefined);
      assert.match(html, new RegExp(`<textarea[^>]* id="${id}"`));
      assert.match(html, /<button[^>]*disabled=""[^>]*>Send</);
    },
  );
});

scenario('web-inspection', 'Plan that fails lint', { covers: draw }, async ({ run, then }) => {
  const line = 'The last planner run left the plan failing osq lint.';
  await then('the conversation says so below the last message', () =>
    assert.ok(words(run({ outcome: line })).includes(`one task now. ${line}`)),
  );
  await then('without such a line it says nothing about the run', () =>
    assert.ok(!words(run()).includes('planner run')),
  );
});

scenario('web-inspection', 'Planner at work', { covers: draw }, async ({ run, then }) => {
  const html = run({ working: true, onSend: null });
  await then('it says that the planner is working and that you can leave the page', () =>
    assert.match(html, /<output[^>]*>The planner is working\..*you can leave the page\./),
  );
  await then('the messages stay and there is no field', () => {
    assert.ok(html.includes('Make it small') && !html.includes('<textarea'));
  });
});

scenario('web-inspection', 'No talk', { covers: draw }, async ({ run, then }) => {
  await then('there is no conversation on the page', () => {
    assert.equal(run({ messages: null }), '');
    assert.equal(run({ onSend: null }), '');
  });
});

scenario('web-inspection', 'Message sent', { covers: requestFor }, async ({ run, then }) => {
  const plan = { verb: 'plan', command: 'osq plan 1 --run', target: null } as const;
  await then('the tap is a plan with the message as its notes', () =>
    assert.deepEqual(run(plan, '', undefined, 'Smaller'), { verb: 'plan', notes: 'Smaller' }),
  );
  await then('Start planning sends a plan without notes', () =>
    assert.deepEqual(run(plan, '', undefined), { verb: 'plan' }),
  );
});

/** Reads the talk from a server that answers like this. */
async function read(status: number, body: unknown) {
  const calls: string[] = [];
  const client = createActionClient(async (input) => {
    calls.push(input);
    if (status === 0) throw new Error('no connection');
    return { status, json: async () => body };
  }, '/p/shop');
  return { calls, messages: await client.talk?.('001-demo') };
}

scenario('web-inspection', 'Reading the talk', { covers: read }, async ({ run, then }) => {
  const { calls, messages } = await run(200, { messages: SAID });
  await then('it asks for `changes/001-demo/talk` and gives the messages', () => {
    assert.deepEqual(calls, ['/p/shop/api/changes/001-demo/talk']);
    assert.deepEqual(messages, SAID);
  });
  await then(
    'a server that refuses, answers something else or cannot be reached gives none',
    async () => {
      const odd = { messages: [{ from: 'cat', text: 'x', at: 'y' }] };
      for (const [status, body] of [
        [404, {}],
        [409, {}],
        [200, {}],
        [200, odd],
        [0, {}],
      ] as const)
        assert.equal((await run(status, body)).messages, null);
    },
  );
});
