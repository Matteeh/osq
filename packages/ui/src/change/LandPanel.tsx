import type { ReactElement, ReactNode } from 'react';
import { Raw } from '../../../design/react/basics.js';
import type { LandDisclosure, LandGate, LandView } from '../contracts.js';
import { elapsedText } from './format.js';
import { diffLine, gateName, landHeadline } from './land-model.js';

function Part({
  title,
  children,
}: { readonly title: string; readonly children: ReactNode }): ReactElement {
  return (
    <section>
      <h3 className="osq-subheading">{title}</h3>
      {children}
    </section>
  );
}

const None = ({ text = 'None' }: { readonly text?: string }): ReactElement => (
  <p className="osq-note">{text}</p>
);

/** `Task 2: failed in 3 sec, exit 7`, with the command under it. */
function GateItem({ gate }: { readonly gate: LandGate }): ReactElement {
  const time = gate.durationSeconds === null ? '' : ` in ${elapsedText(gate.durationSeconds)}`;
  const exit = gate.outcome === 'failed' && gate.exitCode !== null ? `, exit ${gate.exitCode}` : '';
  const findings =
    gate.kind === 'validator' && gate.findings !== null ? `, ${gate.findings} findings` : '';
  return (
    <li>
      <b>{gateName(gate)}</b>: {`${gate.outcome}${time}${exit}${findings}`}
      <Raw code>{gate.command}</Raw>
    </li>
  );
}

function SpecChanges({ land }: { readonly land: LandView }): ReactElement {
  if (land.capabilities.length === 0) return <None />;
  return (
    <>
      {land.capabilities.map((capability) => {
        const lines = [
          ...(['added', 'modified', 'removed'] as const).map(
            (kind) => [kind, capability[kind]] as const,
          ),
          ['renamed', capability.renamed.map((entry) => `${entry.from} → ${entry.to}`)] as const,
        ];
        return (
          <div key={capability.name}>
            <b>{capability.name}</b>
            <ul className="osq-list">
              {lines.map(([kind, names]) =>
                names.length === 0 ? null : (
                  <li key={kind}>
                    {kind}: {names.join(', ')}
                  </li>
                ),
              )}
            </ul>
          </div>
        );
      })}
    </>
  );
}

function Disclosure({ entry }: { readonly entry: LandDisclosure }): ReactElement {
  return (
    <div>
      <b>Task {entry.task}</b>
      {entry.deviated === null ? null : (
        <>
          <p className="osq-note">Did differently</p>
          <Raw>{entry.deviated}</Raw>
        </>
      )}
      {entry.outsideScope === null ? null : (
        <>
          <p className="osq-note">Found outside its scope</p>
          <Raw>{entry.outsideScope}</Raw>
        </>
      )}
    </div>
  );
}

function Stop({
  title,
  reason,
  message,
}: {
  readonly title: string;
  readonly reason: string | null;
  readonly message: string;
}): ReactElement {
  return (
    <Part title={title}>
      {reason === null ? null : <p className="osq-note">{reason}</p>}
      <Raw code>{message}</Raw>
    </Part>
  );
}

/**
 * What landing an archived change will do: its gates, size, spec changes, what
 * the agents disclosed, and any halt or sync stop.
 *
 * @scenario web-inspection: Ready to land
 * @scenario web-inspection: Landed record
 */
export function LandPanel({ land }: { readonly land: LandView }): ReactElement {
  const { gates, disclosures, halt, lastSyncStop } = land;
  return (
    <div className="osq-stack">
      <p className="osq-text">{landHeadline(land)}</p>
      <Part title="Checks">
        {gates.length === 0 ? <None text="None recorded" /> : null}
        <ul className="osq-list">
          {gates.map((gate, index) => (
            <GateItem key={`${gate.kind}-${gate.task ?? index}-${gate.timestamp}`} gate={gate} />
          ))}
        </ul>
      </Part>
      <Part title="Size">
        <p className="osq-text">{diffLine(land) ?? 'Unavailable'}</p>
      </Part>
      <Part title="Spec changes">
        <SpecChanges land={land} />
      </Part>
      <Part title="What the agents reported">
        {disclosures.length === 0 ? <None /> : null}
        {disclosures.map((entry) => (
          <Disclosure key={entry.task} entry={entry} />
        ))}
      </Part>
      {halt === null ? null : <Stop title="Halted" {...halt} />}
      {lastSyncStop === null ? null : (
        <Stop title="Sync stopped" reason={lastSyncStop.reason} message={lastSyncStop.message} />
      )}
    </div>
  );
}
