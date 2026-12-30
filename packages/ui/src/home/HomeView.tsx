import type { ReactElement } from 'react';
import { LoopPicture } from '../../../design/react/loop.js';
import type { Inbox, WebGraph } from '../contracts.js';
import { CHANGES_ROUTE, type Route, routeToHash } from '../router.js';
import { LandedGroup } from './LandedGroup.js';
import { NeedsYouGroup } from './NeedsYouGroup.js';
import { RunningGroup } from './RunningGroup.js';
import { loopSteps } from './loop-model.js';

export interface HomeViewProps {
  readonly inbox: Inbox;
  /** Null until it has loaded; the list does not wait for it. */
  readonly graph?: WebGraph | null;
  readonly onNavigate: (route: Route) => void;
}

function Loop({ graph }: { readonly graph: WebGraph | null }): ReactElement {
  return (
    <section className="home-loop" aria-labelledby="home-loop-title">
      <h2 id="home-loop-title" className="osq-heading">
        Where every change is
      </h2>
      {graph === null ? (
        <p className="osq-note">The picture is on its way.</p>
      ) : (
        <LoopPicture
          label="The loop"
          steps={loopSteps(graph.changes)}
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
 * @adr 020
 * @adr 036
 */
export function HomeView({ inbox, graph = null, onNavigate }: HomeViewProps): ReactElement {
  return (
    <section className="view home-view osq" aria-label="Home">
      <NeedsYouGroup items={inbox.needsYou} onNavigate={onNavigate} />
      <Loop graph={graph} />
      <RunningGroup items={inbox.running} onNavigate={onNavigate} />
      <LandedGroup items={inbox.landed} onNavigate={onNavigate} />
    </section>
  );
}
