import { Menu as AriaMenu, Button, MenuItem, MenuTrigger, Popover } from 'react-aria-components';
import { Icon } from './basics.js';

export interface MenuEntry {
  id: string;
  label: string;
  note?: string;
}

/** A list of things to do. React Aria gives it arrow keys, typing to find, Escape and focus. */
export function Menu({
  label,
  entries,
  onPick,
}: { label: string; entries: readonly MenuEntry[]; onPick: (id: string) => void }) {
  return (
    <MenuTrigger>
      <Button className="osq-menu">
        {label}
        <Icon name="down" size="small" />
      </Button>
      <Popover className="osq osq-menu-list" placement="bottom start">
        <AriaMenu onAction={(id) => onPick(String(id))}>
          {entries.map((entry) => (
            <MenuItem key={entry.id} id={entry.id} textValue={entry.label}>
              {entry.label}
              {entry.note && <small className="osq-note"> {entry.note}</small>}
            </MenuItem>
          ))}
        </AriaMenu>
      </Popover>
    </MenuTrigger>
  );
}
