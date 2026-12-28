import { useState } from 'react';
import {
  AddSlot,
  AgentCard,
  Button,
  ChangeCard,
  ChangeRow,
  Chip,
  Item,
  LockedCheck,
  More,
  Panel,
  PartBox,
  SaveBar,
  ServicePicture,
  SidePanel,
} from '../react/index.js';
import { Section } from './parts.js';
import { c, columns, links, team, touches } from './sample.js';

const no = () => {};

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
