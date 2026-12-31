import type { ReactElement } from 'react';
import { More, OpenNotice, type Tone } from '../../../design/react/basics.js';
import type { ApprovalNotice, ApprovalNotices, NoticeSeverity } from '../contracts.js';

export interface NoticePanelProps {
  readonly notices: ApprovalNotices;
  readonly onOpen: (id: string) => void;
}

const SEVERITY: Record<NoticeSeverity, { word: string; tone: Tone }> = {
  red: { word: 'Read this first', tone: 'red' },
  amber: { word: 'Worth a look', tone: 'amber' },
  grey: { word: 'Good to know', tone: 'neutral' },
};

function NoticeList({
  notices,
  onOpen,
}: {
  readonly notices: readonly ApprovalNotice[];
  readonly onOpen: (id: string) => void;
}): ReactElement {
  return (
    <div className="osq-stack tight">
      {notices.map((notice) => (
        <OpenNotice
          key={notice.id}
          {...SEVERITY[notice.severity]}
          title={notice.label}
          onOpen={() => onOpen(notice.id)}
        >
          {notice.detail}
        </OpenNotice>
      ))}
    </div>
  );
}

/**
 * The approve notices: `Nothing unusual` when nothing red or amber fired, one
 * openable notice each, and the rest behind one line when there are more than
 * `maxShown`.
 *
 * @scenario web-inspection: Quiet notices
 * @scenario web-inspection: More notices than fit
 */
export function NoticePanel({ notices, onOpen }: NoticePanelProps): ReactElement {
  const shown = notices.notices.slice(0, notices.maxShown);
  const folded = notices.notices.slice(notices.maxShown);
  return (
    <>
      <h3 className="osq-subheading">Notices</h3>
      {notices.unusual ? null : <p className="osq-note">Nothing unusual</p>}
      <NoticeList notices={shown} onOpen={onOpen} />
      {folded.length > 0 ? (
        <More label={`${folded.length} more`}>
          <NoticeList notices={folded} onOpen={onOpen} />
        </More>
      ) : null}
    </>
  );
}
