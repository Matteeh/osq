import type { ReactElement } from 'react';
import { LoopPicture } from '../../../design/react/loop.js';
import type { Inbox, StepsDocument, WebGraph } from '../contracts.js';
import { CHANGES_ROUTE, type Route, routeToHash } from '../router.js';
import { LandedGroup } from './LandedGroup.js';
import { NeedsYouGroup } from './NeedsYouGroup.js';
import { RunningGroup } from './RunningGroup.js';
import { loopSteps } from './loop-model.js';
import { whereItHurts } from './pace-model.js';

export interface HomeViewProps {
  readonly inbox: Inbox;
  /** Null until it has loaded; the list does not wait for it. */
  readonly graph?: WebGraph | null;
  /** Null while it loads, and on a server that lacks it. */
  readonly steps?: StepsDocument | null;
  readonly onNavigate: (route: Route) => void;
}

function Loop({
  graph,
  steps,
}: { readonly graph: WebGraph | null; readonly steps: StepsDocument | null }): ReactElement {
  const hurts = steps === null ? [] : whereItHurts(steps);
  return (
    <section className="home-loop" aria-labelledby="home-loop-title">
      <h2 id="home-loop-title" className="osq-heading">
        Where every change is
      </h2>
      {graph !== null && steps !== null && hurts.length > 0 ? (
        <div className="home-hurts">
          <p className="osq-text">{hurts.join(' ')}</p>
          <p className="osq-note">{`From the last ${steps.changes.length} finished changes`}</p>
        </div>
      ) : null}
      {graph === null ? (
        <p className="osq-note">The picture is on its way.</p>
      ) : (
        <LoopPicture
          label="The loop"
          steps={loopSteps(graph.changes, steps)}
          moreHref={routeToHash(CHANGES_ROUTE)}
        />
      )}
    </section>
  );
}

/**
 * The home route: what needs a person first, then the loop with every open
 * change on it, then what runs and what landed. The three lists come from the
 * same projection as the CLI inbox.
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
  onNavigate,
}: HomeViewProps): ReactElement {
  return (
    <section className="view home-view osq" aria-label="Home">
      <NeedsYouGroup items={inbox.needsYou} onNavigate={onNavigate} />
      <Loop graph={graph} steps={steps} />
      <RunningGroup items={inbox.running} onNavigate={onNavigate} />
      <LandedGroup items={inbox.landed} onNavigate={onNavigate} />
    </section>
  );
}
