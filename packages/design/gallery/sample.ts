import type {
  AgentSummary,
  ChangeSummary,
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
