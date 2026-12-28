import { useState } from 'react';
import { Chip, Menu, Segmented, SelectField, TextArea, TextField } from '../react/index.js';
import { Case, Section } from './parts.js';

const no = () => {};

/** Fields and choices. */
export function Forms() {
  const [lens, setLens] = useState('now');
  const [may, setMay] = useState('comment');
  const [on, setOn] = useState(['Server']);
  const flip = (n: string) => setOn(on.includes(n) ? on.filter((x) => x !== n) : [...on, n]);
  return (
    <>
      <Section title="Forms">
        <div className="osq-pair">
          <TextField label="Name" defaultValue="Architecture checker" />
          <SelectField label="From" options={['Plan', 'Approve', 'Build', 'Check', 'Land']} />
        </div>
        <TextArea
          label="What should change, and why?"
          placeholder="Show who committed, because I want to know."
          note="A sentence or two is enough."
        />
        <TextField label="Every" defaultValue="0" error="Use a number above 0." />
        <Case name="Pick one">
          <Segmented
            label="Picture"
            value={lens}
            onChange={setLens}
            options={[
              { id: 'now', label: 'Happening now' },
              { id: 'dec', label: 'Decisions' },
              { id: 'gap', label: 'Missing' },
            ]}
          />
        </Case>
        <Case name="Pick one, full width">
          <div className="w">
            <Segmented
              fill
              label="It may"
              value={may}
              onChange={setMay}
              options={[
                { id: 'write', label: 'Write code' },
                { id: 'comment', label: 'Comment' },
                { id: 'block', label: 'Block' },
              ]}
            />
          </div>
        </Case>
        <Case name="Pick several">
          {['Commands', 'Server', 'Loop'].map((n) => (
            <Chip key={n} on={on.includes(n)} onClick={() => flip(n)}>
              {n}
            </Chip>
          ))}
        </Case>
        <Case name="Menu">
          <Menu
            label="osq"
            entries={[
              { id: 'a', label: 'Start a new service' },
              { id: 'b', label: 'Bring in a project' },
            ]}
            onPick={no}
          />
        </Case>
      </Section>
    </>
  );
}
