import assert from 'node:assert/strict';
import { scenario } from '@matteeh/osq/testing';
import { renderToStaticMarkup } from 'react-dom/server';
import { LoopPicture } from '../packages/design/react/index.js';
import type { SetupDocument, StepsDocument, WebGraph } from '../packages/ui/src/contracts.js';
import { createDashboardData } from '../packages/ui/src/data.js';
import {
  type LoopLayer,
  LoopSection,
  setupSteps,
  setupSummary,
} from '../packages/ui/src/home/index.js';

type Part = SetupDocument['parts'][number];

const part = (id: string, more: Partial<Part> = {}): Part => ({
  at: 'build',
  id,
  kind: 'osq',
  name: id,
  note: `What ${id} does`,
  state: 'on',
  detail: null,
  setting: null,
  stops: [],
  ...more,
});

const SETUP: SetupDocument = {
  parts: [
    part('Coder', { kind: 'agent', detail: 'pi, m1', setting: '[executor]', stops: ['blocked'] }),
    part('File check', { stops: ['scope_violation', 'vcs_violation'] }),
    part('Format', { kind: 'script', state: 'off', setting: '[format]' }),
    part('Validator', { at: 'check', kind: 'agent', state: 'idle', setting: '[validator]' }),
    part('You', { at: 'land', kind: 'you' }),
  ],
};

const stop = (reason: string) => ({ task: '1', reason, at: '2026-12-01T10:00:00.000Z' });
const STEPS = {
  changes: [
    { change: '1', stops: [stop('scope_violation'), stop('vcs_violation')] },
    { change: '2', stops: [stop('blocked'), stop('change_verify_red')] },
  ],
} as unknown as StepsDocument;

scenario('web-inspection', 'Set up on the loop', { covers: setupSteps }, async (test) => {
  const steps = test.run(SETUP, STEPS);
  const partOf = (name: string) =>
    steps.flatMap((step) => step.parts ?? []).find((found) => found.name === name);
  await test.then('each part is on its own step, and no step has a change', () => {
    assert.deepEqual(
      steps.map(({ id, parts }) => [id, parts?.map(({ name }) => name)]),
      [
        ['idea', []],
        ['plan', []],
        ['approve', []],
        ['build', ['Coder', 'File check', 'Format']],
        ['check', ['Validator']],
        ['land', ['You']],
      ],
    );
    assert.ok(steps.every((step) => step.changes.length === 0));
  });
  await test.then(
    'their tags are `Agent`, `osq`, `Off`, `Does not run` and `Your tap`, and only the third and the fourth are off',
    () =>
      assert.deepEqual(
        steps.flatMap((step) => step.parts?.map(({ tag, off }) => [tag, off]) ?? []),
        [
          ['Agent', false],
          ['osq', false],
          ['Off', true],
          ['Does not run', true],
          ['Your tap', false],
        ],
      ),
  );
  await test.then(
    'Coder says `Stopped work 1 time lately.` and `Change it in osq.toml: [executor]`, and File check says 2 times',
    () => {
      assert.deepEqual(partOf('Coder')?.facts, [
        'Stopped work 1 time lately.',
        'Change it in osq.toml: [executor]',
      ]);
      assert.deepEqual(partOf('File check')?.facts, ['Stopped work 2 times lately.']);
    },
  );
  await test.then('Validator says `It is set, but osq does not run it.` first', () =>
    assert.equal(partOf('Validator')?.facts[0], 'It is set, but osq does not run it.'),
  );
  await test.then('without the step times no part says how often it stopped work', () =>
    assert.doesNotMatch(JSON.stringify(test.run(SETUP, null)), /Stopped/),
  );
});

scenario('web-inspection', 'Set up in one line', { covers: setupSummary }, async (test) => {
  await test.each('the line is:', (row) => {
    const named = (names: string, state: Part['state']) =>
      names === 'none' ? [] : names.split(', ').map((name) => part(name, { state }));
    const parts = [part('Coder'), ...named(row.idle, 'idle'), ...named(row.off, 'off')];
    assert.equal(test.run({ parts }), row.line);
  });
});

const GRAPH = { capabilities: [], edges: [], changes: [] } as unknown as WebGraph;

const drawLoop = (layer: LoopLayer, setup: SetupDocument | null): string =>
  renderToStaticMarkup(
    <LoopSection graph={GRAPH} steps={null} setup={setup} layer={layer} onLayer={() => {}} />,
  );

scenario('web-inspection', 'Set up on the home view', { covers: drawLoop }, async (test) => {
  await test.then('with it, a choice between Now and Set up stands beside the heading', () => {
    const html = test.run('now', SETUP);
    assert.match(html, /role="radiogroup" aria-label="What to show"/);
    assert.match(html, /Where every change is/);
    assert.match(html, /<ol aria-label="The loop">/);
  });
  await test.then('Set up draws `What works on a change`, its line and every part', () => {
    const html = test.run('setup', SETUP);
    assert.match(html, /What works on a change/);
    assert.ok(html.includes(setupSummary(SETUP)));
    for (const { name } of SETUP.parts) assert.ok(html.includes(`<b>${name}</b>`), name);
  });
  await test.then('without it, there is no choice and the loop shows every change', () => {
    const html = test.run('setup', null);
    assert.doesNotMatch(html, /radiogroup/);
    assert.match(html, /<ol aria-label="The loop">/);
  });
});

/** Load home from a server that answers `setup` at its own path. */
async function loadSetup(setup: unknown): Promise<unknown> {
  const documents: Record<string, unknown> = {
    '/api/inbox': { needsYou: [], running: [], landed: [] },
    '/api/graph': GRAPH,
    '/api/setup': setup,
  };
  const data = createDashboardData({
    inline: null,
    global: {},
    fetch: async (input) => ({
      ok: documents[input] !== undefined,
      status: documents[input] === undefined ? 404 : 200,
      json: async () => documents[input],
    }),
  });
  const snapshot = await data.load({ name: 'home' });
  data.close();
  assert.ok(snapshot.graph, 'home is loaded');
  return snapshot.setup;
}

scenario('web-inspection', 'Server without a setup', { covers: loadSetup }, async (test) => {
  await test.then('home loads without an error and without a setup', async () => {
    assert.equal(await test.run(undefined), null);
    assert.equal(await test.run({ parts: 'none' }), null);
  });
  await test.then('a server that has one gives it to home', async () =>
    assert.deepEqual(await test.run(SETUP), SETUP),
  );
});

function drawParts(): string {
  const base = { id: 'a', name: 'Format', tag: 'Script', note: 'Tidies files', facts: ['One'] };
  const off = { id: 'b', name: 'Validator', tag: 'Off', note: 'Reads code', facts: [], off: true };
  const step = { id: 'build', name: 'Build', note: 'One task at a time', changes: [] };
  return renderToStaticMarkup(
    <LoopPicture
      label="Parts"
      legend="Dashed is off"
      moreHref="#all"
      steps={[{ ...step, parts: [{ ...base, detail: 'fmt <files>' }, off] }]}
    />,
  );
}

scenario('web-inspection', 'Loop parts drawn', { covers: drawParts }, async ({ run, then }) => {
  const html = run();
  const [format = '', validator = ''] = html.split('<details').slice(1);
  await then('each part is a line of its own with its name and tag, closed at first', () => {
    assert.match(format, /<summary><b>Format<\/b><span>Script<\/span><\/summary>/);
    assert.match(validator, /<summary><b>Validator<\/b><span>Off<\/span><\/summary>/);
    assert.doesNotMatch(html, /<details[^>]* open/);
  });
  await then('it opens to its note, its detail as written and its facts', () => {
    assert.match(format, /Tidies files.*<pre[^>]*>fmt &lt;files&gt;<\/pre>.*One/);
    assert.doesNotMatch(validator, /<pre/);
  });
  await then('only the part that is off is dashed, and the line below is `Dashed is off`', () => {
    assert.doesNotMatch(format, /class="[^"]*off/);
    assert.match(html, /class="osq-loop-part off"/);
    assert.ok(html.endsWith('Dashed is off</p></div>'));
  });
});
