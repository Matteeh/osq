import type { MetricsReport } from '../../../src/core/report/report.js';
import type { ApprovalFlag } from '../../../src/core/spec/digest.js';
import type {
  ApprovalNotice,
  ApprovalNotices,
  NoticeSeverity,
} from '../../../src/core/spec/notices.js';
import type { Inbox } from '../../../src/core/status/inbox.js';
import type {
  WebAction,
  WebActionRequest,
  WebActionResult,
  WebActionsDocument,
} from '../../../src/core/web/web-actions.js';
import type {
  LandDisclosure,
  LandGate,
  LandView,
  WebChange,
  WebDeltaCapability,
  WebDeltaRequirement,
  WebGraph,
  WebReview,
  WebReviewNeed,
} from '../../../src/core/web/web-data.js';
import type { WebServerStatus } from '../../../src/core/web/web-site.js';
import type { DocsSite } from '../../../src/docs/docs-types.js';

export type {
  ApprovalFlag,
  ApprovalNotice,
  ApprovalNotices,
  DocsSite,
  Inbox,
  LandDisclosure,
  LandGate,
  LandView,
  MetricsReport,
  NoticeSeverity,
  WebAction,
  WebActionRequest,
  WebActionResult,
  WebActionsDocument,
  WebChange,
  WebDeltaCapability,
  WebDeltaRequirement,
  WebGraph,
  WebReview,
  WebReviewNeed,
  WebServerStatus,
};

/**
 * When the newest finished changes reached each step, as `/api/steps` sends it.
 * Null is a time osq did not record.
 */
export interface StepsDocument {
  readonly changes: readonly {
    readonly change: string;
    readonly planned: string | null;
    readonly approved: string | null;
    readonly started: string | null;
    readonly built: string | null;
    readonly finished: string | null;
    readonly landed: string | null;
    readonly stops: readonly {
      readonly task: string;
      readonly reason: string;
      readonly at: string;
    }[];
  }[];
}

/**
 * What works on each step of the loop, as `/api/setup` sends it. `idle` is set
 * in `osq.toml`, but osq does not run it.
 */
export interface SetupDocument {
  readonly parts: readonly {
    readonly at: string;
    readonly id: string;
    readonly kind: 'you' | 'agent' | 'script' | 'osq';
    readonly name: string;
    readonly note: string;
    readonly state: 'on' | 'off' | 'idle';
    readonly detail: string | null;
    readonly setting: string | null;
    readonly stops: readonly string[];
  }[];
}

/** Which parts use which other parts, as `/api/links` sends it. A part it lacks is not known. */
export interface LinksDocument {
  readonly parts: readonly { readonly name: string; readonly uses: readonly string[] }[];
}

/**
 * Optional typed documents inlined into the served page. Each field is
 * authoritative only when present; a fully supplied route never touches the
 * network or opens an event stream.
 */
export interface OsqInlineData {
  readonly report?: MetricsReport;
  readonly graph?: WebGraph;
  readonly inbox?: Inbox;
  readonly changes?: Readonly<Record<string, WebChange>>;
}

declare global {
  interface Window {
    __OSQ_DATA__?: OsqInlineData;
  }
}

/** The change currently open in the route, used to scope invalidations. */
export interface OpenChange {
  readonly folderKey: string;
  readonly id: number | null;
}
