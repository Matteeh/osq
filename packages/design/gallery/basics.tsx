import { type IconName, icons } from '../icons.js';
import {
  Button,
  ButtonLink,
  ChangeMark,
  Count,
  Icon,
  Mark,
  Notice,
  Pill,
  Progress,
  TaskList,
  type Tone,
} from '../react/index.js';
import { Case, Section } from './parts.js';
import { c } from './sample.js';

const tones: [Tone, string][] = [
  ['neutral', 'Waiting'],
  ['blue', 'Building'],
  ['green', 'Ready to land'],
  ['red', 'Stuck'],
  ['amber', 'Stopped working'],
  ['accent', 'Plan ready'],
];

function Colours() {
  const names = [
    'bg',
    'surface',
    'line',
    'fg',
    'muted',
    'accent',
    'accent-soft',
    'pill',
    'blue',
    'blue-fg',
    'green',
    'green-fg',
    'red',
    'red-fg',
    'amber',
    'amber-fg',
  ];
  return (
    <div className="swatches">
      {names.map((n) => (
        <div key={n}>
          <i style={{ background: `var(--${n})` }} />
          <span className="osq-note">{n}</span>
        </div>
      ))}
    </div>
  );
}

/** Colours, text, icons, buttons and states. */
export function Basics() {
  return (
    <>
      <Section title="Colours">
        <Colours />
      </Section>
      <Section title="Text">
        <p className="osq-title">Page title, 30</p>
        <p className="osq-heading">Section heading, 21</p>
        <p className="osq-subheading">Small heading, 16</p>
        <p className="osq-text">
          Reading text, 16. osq runs every test itself before a task counts as done.
        </p>
        <p className="osq-note">Note, 14</p>
        <p className="osq-mono">crates/kernel/loop/src/lib.rs</p>
        <pre className="osq-code">osq approve 424</pre>
      </Section>
      <Section title="Icons">
        <div className="icons">
          {(Object.keys(icons) as IconName[]).map((n) => (
            <div key={n}>
              <Icon name={n} />
              <span className="osq-note">{n}</span>
            </div>
          ))}
        </div>
      </Section>
      <Section title="Buttons">
        <Case name="Primary, one per view">
          <Button kind="primary">Land it</Button>
          <Button kind="primary" disabled>
            Land it
          </Button>
        </Case>
        <Case name="Secondary">
          <Button>See why</Button>
          <ButtonLink href="#new">New change</ButtonLink>
          <Button disabled>See why</Button>
        </Case>
        <Case name="Text">
          <Button kind="text">Drop it</Button>
          <button type="button" className="osq-link">
            a link in text
          </button>
        </Case>
      </Section>
      <Section title="State">
        <Case name="Pill">
          {tones.map(([tone, text]) => (
            <Pill key={tone} tone={tone}>
              {text}
            </Pill>
          ))}
        </Case>
        <Case name="Happening now">
          <Pill tone="blue" live>
            Building
          </Pill>
        </Case>
        <Case name="Count">
          <Count label="need you">{3}</Count>
        </Case>
        <Case name="A change in a part">
          {Object.values(c).map((change) => (
            <ChangeMark key={change.id} change={change} />
          ))}
        </Case>
        <Case name="Mark">
          <Mark tone="green" state="done">
            420
          </Mark>
        </Case>
        <Case name="Progress">
          <div className="w">
            <Progress steps={['done', 'done', 'running', 'waiting']} />
            <Progress steps={['done', 'failed', 'waiting']} />
          </div>
        </Case>
        <Case name="Tasks">
          <TaskList
            tasks={[
              { title: 'Old specs still parse', state: 'done' },
              { title: 'New headings are read', state: 'running' },
              { title: 'The weekly check passes', state: 'failed' },
              { title: 'A page lists the differences', state: 'waiting' },
            ]}
          />
        </Case>
        <Case name="Notice">
          <div className="osq-stack tight w">
            <Notice tone="red" title="Task 3 failed twice">
              Both attempts broke the same test.
            </Notice>
            <Notice tone="green" title="Every check passed" />
            <Notice tone="amber" title="This worked before">
              A later change broke it.
            </Notice>
            <Notice title="Nothing is built until you say yes" />
          </div>
        </Case>
      </Section>
    </>
  );
}
