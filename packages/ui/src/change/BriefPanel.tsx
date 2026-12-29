import type { ReactElement } from 'react';
import { Raw } from '../../../design/react/basics.js';

export interface BriefPanelProps {
  readonly brief: string | null;
  readonly goal: string;
}

/** The brief as it was written, or the proposal's goal and a line that says so. */
export function BriefPanel({ brief, goal }: BriefPanelProps): ReactElement {
  if (brief !== null && brief.length > 0) return <Raw>{brief}</Raw>;
  return (
    <>
      <p className="osq-note">No brief was recorded; the proposal goal follows.</p>
      <Raw>{goal}</Raw>
    </>
  );
}
