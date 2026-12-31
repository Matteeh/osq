import { useState } from 'react';
import {
  ActionBar,
  AddSlot,
  AgentCard,
  Bars,
  Button,
  ChangeCard,
  ChangeRow,
  Chip,
  Columns,
  Figures,
  Item,
  LockedCheck,
  LoopPicture,
  More,
  OpenNotice,
  Panel,
  PartBox,
  Prose,
  Raw,
  SaveBar,
  ServicePicture,
  SidePanel,
  Talk,
  TaskList,
} from '../react/index.js';
import { Section } from './parts.js';
import {
  c,
  columns,
  links,
  loop,
  loopParts,
  numbers,
  talk,
  team,
  text,
  touches,
} from './sample.js';

const no = () => {};
const quiet = loop.map((step) => ({ ...step, changes: [], crowded: undefined }));
const worked = quiet.map((step) => ({ ...step, pace: undefined, parts: loopParts }));

/** What the app is made of: changes, the picture, agents and the side panel. */
export function Pieces() {
  const [side, setSide] = useState(false);
  const [lit, setLit] = useState<string>();
  return (
    <>
      <Section title="Changes">
        <div className="cards">
          <ChangeCard change={c.stuck} onOpen={no} waitsForYou />
          <ChangeCard change={c.plan} onOpen={no} waitsForYou />
          <ChangeCard change={c.build} onOpen={no} />
          <ChangeCard change={c.wait} onOpen={no} />
        </div>
        <Panel label="A list of changes">
          <h3 className="osq-subheading">In a list</h3>
          <ChangeRow
            change={c.land}
            onOpen={no}
            action={{ label: 'Land it', primary: true, run: no }}
          />
          <ChangeRow change={c.check} onOpen={no} />
          <ChangeRow change={c.wait} href="#wait" />
          <ChangeRow change={c.build} />
          <Item
            title="026 OpenSpec in Rust"
            note="Specs are read and checked in Rust."
            onOpen={no}
          />
          <More label="Landed lately">
            <p className="osq-note">Nothing this week.</p>
          </More>
        </Panel>
      </Section>
      <Section title="One change" note="What the page of a change is made of.">
        <OpenNotice tone="red" word="Read this first" title="removes requirements">
          web-inspection: Changes list
        </OpenNotice>
        <OpenNotice tone="amber" word="Worth a look" title="assumptions">
          The list opens on Open.
        </OpenNotice>
        <OpenNotice word="Good to know" title="new capability">
          billing
        </OpenNotice>
        <Raw>{'Text as it was written,\nwith its own line breaks.'}</Raw>
        <Raw code>pnpm verify</Raw>
        <TaskList
          tasks={[
            { title: '1. Read the file', state: 'done', note: 'Done · 1 attempt · 4 min · $0.12' },
            {
              title: '2. Write the test',
              state: 'failed',
              note: 'Dead · 2 attempts · 9 min',
              more: (
                <More label="Task 2 details" open>
                  <Raw code>pnpm verify</Raw>
                </More>
              ),
            },
            { title: '3. Update the page', state: 'waiting', note: 'Waiting' },
          ]}
        />
        <ActionBar>
          <p className="osq-note">Read these before you approve: removes requirements</p>
          <div className="osq-row">
            <Button kind="primary" disabled>
              Approve 424
            </Button>
            <Button>Plan again</Button>
          </div>
        </ActionBar>
      </Section>
      <Section title="The picture of a service" note="Pick a change to light its path.">
        <div className="osq-row">
          {[c.land, c.build, c.check].map((x) => (
            <Chip
              key={x.id}
              on={lit === x.id}
              onClick={() => setLit(lit === x.id ? undefined : x.id)}
            >
              {x.number}
            </Chip>
          ))}
        </div>
        <ServicePicture
          rulesNote="rules for the whole program"
          rulesCount="11 decisions"
          columns={columns}
          links={links}
          lit={lit ? touches[lit] : undefined}
          onOpen={no}
        />
        <div className="cards">
          <PartBox part={{ id: 'a', icon: 'git', name: 'Built', note: 'quiet' }} onOpen={no} />
          <PartBox
            part={{
              id: 'b',
              icon: 'globe',
              name: 'Not built yet',
              note: 'planned',
              look: 'planned',
            }}
            onOpen={no}
          />
          <PartBox
            part={{
              id: 'd',
              icon: 'database',
              name: 'Something missing',
              note: '3 scenarios without a test',
              look: 'missing',
            }}
            onOpen={no}
          />
          <PartBox
            part={{ id: 'e', icon: 'clock', name: 'Selected', note: 'quiet' }}
            selected
            onOpen={no}
          />
        </div>
      </Section>
      <Section title="The loop" note="Every open change, on the step it is at.">
        <LoopPicture label="A busy loop" steps={loop} moreHref="#all" />
        <div className="frame phone">
          <LoopPicture label="An empty loop" steps={quiet} moreHref="#all" />
        </div>
        <LoopPicture label="What works on it" steps={worked} moreHref="#all" legend="Dashed: off" />
      </Section>
      <Section title="Numbers" note="One colour, and every value written out.">
        <Figures items={numbers.figures} />
        <div className="cards">
          <Bars label="Why work stopped" rows={numbers.bars} />
          <Columns label="Finished each week" columns={numbers.columns} />
        </div>
      </Section>
      <Section title="A text to read" note="Drawn from the Markdown a decision is written in.">
        <Prose>{text}</Prose>
      </Section>
      <Section title="A conversation" note="Your own messages stand on the right and say You.">
        <Talk label="What was said" entries={talk} />
      </Section>
      <Section title="Agents">
        <div className="cards">
          {team.map((a) => (
            <AgentCard key={a.id} agent={a} onOpen={no} />
          ))}
          <AgentCard
            agent={{
              id: 'x',
              name: 'Architecture checker',
              job: 'Checks against your decisions',
              may: 'can block',
              value: 'Consistency',
            }}
            selected
            onOpen={no}
          />
          <LockedCheck name="You approve" note="Nothing is built without it. Always on." />
          <AddSlot label="Add an agent" onAdd={no} />
        </div>
        <SaveBar title="You changed the team" note="Nothing runs differently until you save.">
          <Button>Undo</Button>
          <Button kind="primary">Save</Button>
        </SaveBar>
      </Section>
      <Section title="Side panel">
        <div>
          <Button onClick={() => setSide(true)}>Open it</Button>
        </div>
        {side && (
          <SidePanel label="Example" onClose={() => setSide(false)}>
            <div className="osq-stack">
              <h2 className="osq-heading">Over the whole window</h2>
              <p className="osq-text">Escape or a click outside closes it.</p>
            </div>
          </SidePanel>
        )}
      </Section>
    </>
  );
}
