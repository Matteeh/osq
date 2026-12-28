import { cx } from './basics.js';

export interface AgentSummary {
  id: string;
  name: string;
  job: string;
  may: string;
  value?: string;
  workingOn?: string;
}

export function AgentCard({
  agent,
  onOpen,
  selected,
}: { agent: AgentSummary; onOpen: (id: string) => void; selected?: boolean }) {
  return (
    <button
      type="button"
      className={cx('osq-card osq-agent', selected && 'selected')}
      onClick={() => onOpen(agent.id)}
    >
      <span className="osq-row apart">
        <b>{agent.name}</b>
        {agent.value && <span className="osq-note">{agent.value}</span>}
      </span>
      <small>{agent.job}</small>
      <small>{agent.may}</small>
      {agent.workingOn && <small className="now">Working on {agent.workingOn}</small>}
    </button>
  );
}

/** A check osq always runs. It cannot be opened or removed, so it is not a button. */
export function LockedCheck({ name, note }: { name: string; note: string }) {
  return (
    <div className="osq-lock">
      <b>{name}</b>
      <small>{note}</small>
    </div>
  );
}

export function AddSlot({ label, onAdd }: { label: string; onAdd: () => void }) {
  return (
    <button type="button" className="osq-add" onClick={onAdd}>
      {label}
    </button>
  );
}
