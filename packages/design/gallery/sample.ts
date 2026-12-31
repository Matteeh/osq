import type {
  AgentSummary,
  ChangeSummary,
  LoopChange,
  LoopPart,
  LoopStep,
  Page,
  PartLink,
  PictureColumn,
  StepState,
} from '../react/index.js';

const change = (
  number: string,
  title: string,
  status: string,
  tone: ChangeSummary['tone'],
  note: string,
  steps: StepState[],
  live = false,
): ChangeSummary => ({
  id: number,
  number,
  title,
  status,
  tone,
  note,
  steps,
  live,
});
export const c = {
  stuck: change(
    '423',
    'Features reach osq’s state only through storage',
    'Stuck',
    'red',
    'Task 3 failed twice in the same way',
    ['done', 'done', 'failed', 'waiting'],
  ),
  land: change(
    '420',
    'osq commits on a machine without a git name',
    'Ready to land',
    'green',
    'Every check passed',
    ['done', 'done', 'done'],
  ),
  plan: change(
    '424',
    'Specs follow OpenSpec 2',
    'Plan ready',
    'accent',
    '3 tasks, ready for you to read',
    [],
  ),
  build: change(
    '421',
    'osq gets its first Rust server',
    'Building',
    'blue',
    'Task 2 of 4',
    ['done', 'running', 'waiting', 'waiting'],
    true,
  ),
  check: change(
    '422',
    'osq catches two planning mistakes early',
    'Checking',
    'blue',
    'osq runs every test',
    ['done', 'done'],
    true,
  ),
  wait: {
    ...change('', 'The dashboard updates itself', 'Waiting', 'neutral', 'Waits for 421', []),
    id: 'wait',
    number: undefined,
  },
};
export const columns: PictureColumn[] = [
  {
    title: 'Ways in',
    parts: [
      { id: 'cli', icon: 'terminal', name: 'Commands', note: 'quiet' },
      {
        id: 'server',
        icon: 'globe',
        name: 'Server',
        note: 'not built yet',
        changes: [c.build],
        look: 'planned',
      },
      { id: 'loop', icon: 'clock', name: 'Loop', note: 'quiet' },
    ],
  },
  {
    title: 'Logic',
    parts: [
      {
        id: 'features',
        icon: 'logic',
        name: 'Features',
        note: 'quiet',
        changes: [c.stuck, c.build, c.check],
      },
      { id: 'core', icon: 'shield', name: 'Core rules', note: 'quiet' },
      { id: 'specs', icon: 'file', name: 'Spec rules', note: 'quiet', changes: [c.plan, c.check] },
      { id: 'helpers', icon: 'folder', name: 'Helpers', note: 'quiet', changes: [c.land] },
    ],
  },
  {
    title: 'Ways out',
    parts: [
      { id: 'state', icon: 'database', name: 'State', note: 'quiet', changes: [c.stuck] },
      { id: 'git', icon: 'git', name: 'Git', note: 'quiet', changes: [c.land] },
      { id: 'agents', icon: 'robot', name: 'Agents and checks', note: 'quiet' },
      { id: 'settings', icon: 'settings', name: 'Settings', note: 'quiet', changes: [c.build] },
    ],
  },
];
export const links: PartLink[] = [
  { from: 'cli', to: 'features' },
  { from: 'server', to: 'features', busy: true },
  { from: 'loop', to: 'features' },
  { from: 'features', to: 'state' },
  { from: 'features', to: 'git' },
  { from: 'features', to: 'agents' },
  { from: 'features', to: 'settings', busy: true },
];
export const touches: Record<string, string[]> = {
  '420': ['git', 'helpers'],
  '421': ['server', 'features', 'settings'],
  '422': ['features', 'specs'],
  '423': ['features', 'state'],
  '424': ['specs'],
};
export const pages: Page[] = [
  { id: 'home', label: 'Home', icon: 'eye', waiting: 3 },
  { id: 'agents', label: 'Agents', icon: 'robot' },
];
export const team: AgentSummary[] = [
  { id: 'planner', name: 'Planner', job: 'Turns a brief into a plan', may: 'writes plans' },
  {
    id: 'coder',
    name: 'Coder',
    job: 'Builds one task at a time',
    may: 'writes code',
    workingOn: '421',
  },
  {
    id: 'validator',
    name: 'Validator',
    job: 'Checks code and tests against the spec',
    may: 'comments only',
    workingOn: '422',
  },
];

const at = (change: ChangeSummary, waits?: boolean): LoopChange => ({
  id: change.id,
  number: change.number,
  title: change.title,
  status: change.status,
  tone: change.tone,
  href: `#${change.id}`,
  waits,
});

/** What works on a step: one that runs, and one that is off. */
export const loopParts: LoopPart[] = [
  {
    id: 'format',
    name: 'Format',
    tag: 'Script',
    note: 'Tidies the files the task changed.',
    detail: 'rustfmt {files}',
    facts: ['Change it in osq.toml: [format]'],
  },
  { id: 'validator', name: 'Validator', tag: 'Off', note: 'Reads the code.', facts: [], off: true },
];

/** A busy loop: every state a change can be drawn in, and one crowded step. */
export const loop: LoopStep[] = [
  { id: 'idea', name: 'Idea', note: 'You say what you want', changes: [] },
  { id: 'plan', name: 'Plan', note: 'An agent writes the plan', changes: [at(c.wait)] },
  {
    id: 'approve',
    name: 'Approve',
    note: 'You read the plan and say yes',
    yours: true,
    changes: [at(c.plan, true)],
  },
  {
    id: 'build',
    name: 'Build',
    note: 'One task at a time',
    pace: 'Usually 29 min, stopped 11 times',
    changes: [at(c.build)],
  },
  { id: 'check', name: 'Check', note: 'The whole change is tested', changes: [at(c.stuck, true)] },
  {
    id: 'land',
    name: 'Land',
    note: 'You put it into the project',
    yours: true,
    crowded: 'Crowded: 4 wait for you',
    changes: [1, 2, 3, 4].map((n) => ({ ...at(c.land, true), id: `land-${n}` })),
  },
];

export const numbers = {
  figures: [
    { label: 'Tasks right on the first try', value: '93%', note: '77 of 83 · 91% before' },
    { label: 'Building one change usually costs', value: '$0.15', note: '$0.17 before' },
    { label: 'A number nobody recorded', value: 'not recorded' },
  ],
  bars: [
    { id: 'a', name: "The whole project's check failed", size: 55, value: '55' },
    { id: 'b', name: 'A row that opens a page', size: 26, value: '26', href: '#row' },
    { id: 'c', name: 'It ran out of time', size: 11, value: '11' },
  ],
  columns: [
    { id: 'a', name: '7 Dec', size: 4 },
    { id: 'b', name: '14 Dec', size: 0 },
    { id: 'c', name: '21 Dec', size: 11 },
    { id: 'd', name: '28 Dec', size: 37 },
  ],
};

export const text = `## Decision

The **server** is one program. It starts with \`osq serve\`.

1. Read the request.
2. Call the feature:
   - never two at once;
   - never without a check.

| Layer | Knows about |
| --- | --- |
| transport | HTTP |
| features | changes and tasks |

\`\`\`
osq serve --port 4173
\`\`\``;

export const talk = [
  { id: 'a', name: 'You', text: 'Can the search also look at decisions?', at: '14:02', mine: true },
  {
    id: 'b',
    name: 'Planner',
    text: 'Yes. I added it to **task 2**. Should it find retired decisions too?',
    at: '14:06',
  },
];
