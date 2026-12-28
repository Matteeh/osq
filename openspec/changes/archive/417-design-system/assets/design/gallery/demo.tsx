import { useState } from 'react';
import {
  AgentCard,
  AppShell,
  Button,
  ChangeRow,
  type ChangeSummary,
  Chip,
  LockedCheck,
  Menu,
  Panel,
  ServicePicture,
  SidePanel,
  TaskList,
} from '../react/index.js';
import { c, columns, links, pages, team, touches } from './sample.js';

const all = Object.values(c);
const name = (id: string) =>
  columns.flatMap((column) => column.parts).find((part) => part.id === id)?.name ?? id;

function ChangeDetail({ change }: { change: ChangeSummary }) {
  return (
    <div className="osq-stack">
      <span className="osq-note">Change {change.number}</span>
      <h2 className="osq-heading">{change.title}</h2>
      <p className="osq-text">{change.note}.</p>
      {change.steps.length > 0 && (
        <TaskList tasks={change.steps.map((state, i) => ({ title: `Task ${i + 1}`, state }))} />
      )}
      <h3 className="osq-subheading">Parts it touches</h3>
      <div className="osq-row">
        {(touches[change.id] ?? []).map((id) => (
          <Chip key={id} onClick={() => {}}>
            {name(id)}
          </Chip>
        ))}
      </div>
    </div>
  );
}

/** A stand-in screen, made only of shared components and sample data. */
export function Demo() {
  const [page, setPage] = useState('home');
  const [open, setOpen] = useState<ChangeSummary>();
  const [part, setPart] = useState<string>();
  const [toast, setToast] = useState<string>();
  const show = (id: string) => setOpen(all.find((change) => change.id === id));
  const say = () => setToast('This is a demo, so nothing happened');
  return (
    <AppShell
      brand={
        <Menu
          label="osq"
          entries={[
            { id: 'osq', label: 'osq', note: 'This project' },
            { id: 'new', label: 'Bring in a project' },
          ]}
          onPick={say}
        />
      }
      pages={pages}
      page={page}
      onPage={setPage}
      embedded
      toast={toast}
      panel={
        open && (
          <SidePanel inside label={open.title} onClose={() => setOpen(undefined)}>
            <ChangeDetail change={open} />
          </SidePanel>
        )
      }
    >
      {page === 'home' ? (
        <div className="osq-split">
          <div className="osq-stack">
            <div className="osq-row apart">
              <h1 className="osq-title">osq</h1>
              <Button kind="primary" onClick={say}>
                New change
              </Button>
            </div>
            <ServicePicture
              rulesNote="rules for the whole program"
              rulesCount="11 decisions"
              columns={columns}
              links={links}
              selected={part}
              onOpen={(id) => setPart(part === id ? undefined : id)}
            />
          </div>
          <Panel label="What needs you">
            <h2 className="osq-heading">3 need you</h2>
            <ChangeRow change={c.stuck} onOpen={show} action={{ label: 'See why', run: show }} />
            <ChangeRow
              change={c.land}
              onOpen={show}
              action={{ label: 'Land it', primary: true, run: say }}
            />
            <ChangeRow
              change={c.plan}
              onOpen={show}
              action={{ label: 'Read the plan', run: show }}
            />
            <h3 className="osq-subheading">Working now</h3>
            <ChangeRow change={c.build} onOpen={show} />
          </Panel>
        </div>
      ) : (
        <div className="osq-stack">
          <h1 className="osq-title">Agents</h1>
          {team.map((agent) => (
            <AgentCard key={agent.id} agent={agent} onOpen={say} />
          ))}
          <LockedCheck name="Verify each task" note="osq runs the tests itself. Always on." />
        </div>
      )}
    </AppShell>
  );
}
