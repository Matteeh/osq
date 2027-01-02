import { type ReactElement, useState } from 'react';
import { Notice } from '../../../design/react/basics.js';
import type { Inbox, SetupDocument, StepsDocument, WebGraph } from '../contracts.js';
import { HomeList } from './HomeList.js';
import { type LoopLayer, LoopSection } from './LoopSection.js';
import { landedRow, needsYouRow, runningRow } from './rows-model.js';

export interface HomeViewProps {
  readonly inbox: Inbox;
  /** Null until it has loaded; the list does not wait for it. */
  readonly graph?: WebGraph | null;
  /** Null while it loads, and on a server that lacks it. */
  readonly steps?: StepsDocument | null;
  /** Null while it loads, and on a server that lacks it. */
  readonly setup?: SetupDocument | null;
}

/**
 * The home route: what needs a person first, then the loop with every open
 * change or everything that works on one, then what runs and what landed. The
 * three lists come from the same projection as the CLI inbox.
 *
 * @scenario web-inspection: Home in order
 * @scenario web-inspection: Home of a new project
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
}: HomeViewProps): ReactElement {
  const [layer, setLayer] = useState<LoopLayer>('now');
  return (
    <section className="view home-view osq" aria-label="Home">
      {graph?.changes.length === 0 ? (
        <Notice title="No changes yet">
          A change starts with what you want, in your own words. Press New change, and the planner
          writes a plan for you to approve.
        </Notice>
      ) : null}
      <HomeList
        id="home-needs-you"
        title="Needs you"
        empty="Nothing needs you."
        rows={inbox.needsYou.map((item) => needsYouRow(item, graph))}
      />
      <LoopSection {...{ graph, steps, setup, layer }} onLayer={setLayer} />
      <HomeList
        id="home-running"
        title="Running"
        empty="Nothing is running."
        rows={inbox.running.map((item) => runningRow(item))}
      />
      <HomeList
        id="home-landed"
        title="Landed since last look"
        empty="Nothing landed since your last look."
        rows={inbox.landed.map((item) => landedRow(item))}
      />
    </section>
  );
}
