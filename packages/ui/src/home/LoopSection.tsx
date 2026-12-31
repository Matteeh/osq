import type { ReactElement } from 'react';
import { Segmented } from '../../../design/react/form.js';
import { LoopPicture } from '../../../design/react/loop.js';
import type { SetupDocument, StepsDocument, WebGraph } from '../contracts.js';
import { CHANGES_ROUTE, routeToHash } from '../router.js';
import { loopSteps } from './loop-model.js';
import { whereItHurts } from './pace-model.js';
import { setupSteps, setupSummary } from './setup-model.js';

export type LoopLayer = 'now' | 'setup';

export interface LoopSectionProps {
  readonly graph: WebGraph | null;
  readonly steps: StepsDocument | null;
  readonly setup: SetupDocument | null;
  readonly layer: LoopLayer;
  readonly onLayer: (layer: LoopLayer) => void;
}

const LAYERS: readonly { id: LoopLayer; label: string }[] = [
  { id: 'now', label: 'Now' },
  { id: 'setup', label: 'Set up' },
];

const MORE = routeToHash(CHANGES_ROUTE);

function Now({ graph, steps }: Pick<LoopSectionProps, 'graph' | 'steps'>): ReactElement {
  if (graph === null) return <p className="osq-note">The picture is on its way.</p>;
  const hurts = steps === null ? [] : whereItHurts(steps);
  return (
    <>
      {steps !== null && hurts.length > 0 ? (
        <div className="home-hurts">
          <p className="osq-text">{hurts.join(' ')}</p>
          <p className="osq-note">{`From the last ${steps.changes.length} finished changes`}</p>
        </div>
      ) : null}
      <LoopPicture label="The loop" steps={loopSteps(graph.changes, steps)} moreHref={MORE} />
    </>
  );
}

function SetUp({
  setup,
  steps,
}: { readonly setup: SetupDocument; readonly steps: StepsDocument | null }): ReactElement {
  return (
    <>
      <p className="osq-text home-hurts">{setupSummary(setup)}</p>
      <LoopPicture
        label="What works on each step"
        steps={setupSteps(setup, steps)}
        moreHref={MORE}
        legend="Press a line to see what it does and where to change it. A dashed one does not run."
      />
    </>
  );
}

/**
 * The loop with one layer on it: where every change is, or what works on each
 * step. A server that does not know its setup shows the first one only.
 *
 * @scenario web-inspection: Set up on the home view
 * @adr 020
 * @adr 036
 */
export function LoopSection({
  graph,
  steps,
  setup,
  layer,
  onLayer,
}: LoopSectionProps): ReactElement {
  const setsUp = setup !== null && layer === 'setup';
  return (
    <section className="home-loop" aria-labelledby="home-loop-title">
      <div className="osq-row apart home-loop-top">
        <h2 id="home-loop-title" className="osq-heading">
          {setsUp ? 'What works on a change' : 'Where every change is'}
        </h2>
        {setup !== null ? (
          <Segmented label="What to show" options={LAYERS} value={layer} onChange={onLayer} />
        ) : null}
      </div>
      {setsUp ? <SetUp setup={setup} steps={steps} /> : <Now graph={graph} steps={steps} />}
    </section>
  );
}
