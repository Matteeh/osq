import { type ReactElement, useEffect, useRef, useState } from 'react';
import { Button } from '../../../design/react/basics.js';
import { TextField } from '../../../design/react/form.js';
import { Menu, type MenuEntry } from '../../../design/react/menu.js';
import { SidePanel } from '../../../design/react/shell.js';
import type { WebAction, WebActionsDocument } from '../contracts.js';

const isRetryChange = (action: WebAction): boolean =>
  action.verb === 'retry' && (action.target === null || action.target === 'change');

/**
 * What the head's menu offers: the things you rarely do, so they are not
 * buttons on the page.
 *
 * @scenario web-inspection: Menu entries
 * @adr 013
 */
export function menuEntries(document: WebActionsDocument): MenuEntry[] {
  const entries: MenuEntry[] = [];
  if (document.actions.some(isRetryChange)) entries.push({ id: 'retry', label: 'Retry change' });
  if (document.actions.some((action) => action.verb === 'reject')) {
    entries.push({ id: 'reject', label: 'Reject…' });
  }
  return entries;
}

export interface RejectFormProps {
  readonly pending: boolean;
  readonly reason: string;
  readonly onReasonChange: (reason: string) => void;
  readonly onReject: () => void;
}

/** The reason osq keeps with a rejected change, and the button that waits for it. */
export function RejectForm(props: RejectFormProps): ReactElement {
  const { pending, reason, onReasonChange, onReject } = props;
  return (
    <div className="osq-stack">
      <h2 className="osq-heading">Reject this change</h2>
      <TextField
        label="Reason"
        note="osq keeps it with the change, so a planner knows next time."
        value={reason}
        onChange={(event) => onReasonChange(event.target.value)}
      />
      <div>
        <Button kind="primary" disabled={pending || reason.trim().length === 0} onClick={onReject}>
          Reject
        </Button>
      </div>
    </div>
  );
}

export interface ActionMenuProps {
  readonly document: WebActionsDocument;
  readonly pending: boolean;
  readonly reason: string;
  readonly onReasonChange: (reason: string) => void;
  readonly onRun: (action: WebAction) => void;
}

/** The head's menu. It is not there when it would be empty. */
export function ActionMenu(props: ActionMenuProps): ReactElement | null {
  const { document, pending, onRun } = props;
  const [rejecting, setRejecting] = useState(false);
  const menu = useRef<HTMLDivElement>(null);
  const wasRejecting = useRef(false);
  // The menu item that opened the panel is gone, so focus goes back to the menu.
  useEffect(() => {
    if (wasRejecting.current && !rejecting) menu.current?.querySelector('button')?.focus();
    wasRejecting.current = rejecting;
  }, [rejecting]);
  const entries = menuEntries(document);
  if (entries.length === 0) return null;
  const run = (action: WebAction | undefined): void => {
    if (action !== undefined && !pending) onRun(action);
  };
  return (
    <div ref={menu}>
      <Menu
        label="More actions"
        entries={entries}
        onPick={(id) =>
          id === 'reject' ? setRejecting(true) : run(document.actions.find(isRetryChange))
        }
      />
      {rejecting ? (
        <SidePanel label="Reject this change" onClose={() => setRejecting(false)}>
          <RejectForm
            pending={pending}
            reason={props.reason}
            onReasonChange={props.onReasonChange}
            onReject={() => {
              setRejecting(false);
              run(document.actions.find((action) => action.verb === 'reject'));
            }}
          />
        </SidePanel>
      ) : null}
    </div>
  );
}
