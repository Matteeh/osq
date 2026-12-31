import { type ReactElement, useState } from 'react';
import type { Inbox, SetupDocument, StepsDocument, WebGraph } from '../contracts.js';
import type { Route } from '../router.js';
import { LandedGroup } from './LandedGroup.js';
import { type LoopLayer, LoopSection } from './LoopSection.js';
import { NeedsYouGroup } from './NeedsYouGroup.js';
import { RunningGroup } from './RunningGroup.js';

export interface HomeViewProps {
  readonly inbox: Inbox;
  /** Null until it has loaded; the list does not wait for it. */
  readonly graph?: WebGraph | null;
  /** Null while it loads, and on a server that lacks it. */
  readonly steps?: StepsDocument | null;
  /** Null while it loads, and on a server that lacks it. */
  readonly setup?: SetupDocument | null;
  readonly onNavigate: (route: Route) => void;
}

/**
 * The home route: what needs a person first, then the loop with every open
 * change or everything that works on one, then what runs and what landed. The
 * three lists come from the same projection as the CLI inbox.
 *
 * @scenario web-inspection: Home in order
 * @scenario web-inspection: Home before the picture
 * @scenario web-inspection: Where it hurts
 * @adr 020
 * @adr 036
 */
export function HomeView({
  inbox,
  graph = null,
  steps = null,
  setup = null,
  onNavigate,
}: HomeViewProps): ReactElement {
  const [layer, setLayer] = useState<LoopLayer>('now');
  return (
    <section className="view home-view osq" aria-label="Home">
      <NeedsYouGroup items={inbox.needsYou} onNavigate={onNavigate} />
      <LoopSection {...{ graph, steps, setup, layer }} onLayer={setLayer} />
      <RunningGroup items={inbox.running} onNavigate={onNavigate} />
      <LandedGroup items={inbox.landed} onNavigate={onNavigate} />
    </section>
  );
}
