import type { Page } from '../../../design/react/shell.js';
import type { DashboardSnapshot } from '../data.js';
import { type Route, routeToHash } from '../router.js';

/** The frame model: which menu entry, title and documents belong to a route. No I/O, no React. */

type MenuId = 'home' | 'changes' | 'system' | 'report' | 'docs';

const MENU: readonly { id: MenuId; label: string; icon: Page['icon'] }[] = [
  { id: 'home', label: 'Home', icon: 'home' },
  { id: 'changes', label: 'Changes', icon: 'list' },
  { id: 'system', label: 'System', icon: 'logic' },
  { id: 'report', label: 'Report', icon: 'chart' },
  { id: 'docs', label: 'Docs', icon: 'book' },
];

/**
 * The menu entry a route belongs to: a change and a new one are under Changes, a part under System, a docs page
 * under Docs.
 *
 * @scenario web-inspection: Menu entry and title of a route
 * @adr 020
 */
export function menuIdOf(route: Route): MenuId {
  if (route.name === 'change' || route.name === 'new') return 'changes';
  if (route.name === 'system-part') return 'system';
  if (route.name === 'docs-capability' || route.name === 'docs-adr') return 'docs';
  return route.name;
}

/**
 * The browser tab's title: what is open first, so tabs can be told apart.
 *
 * @scenario web-inspection: Menu entry and title of a route
 * @adr 020
 */
export function pageTitle(route: Route): string {
  if (route.name === 'change') return `${route.folderKey} · osq`;
  if (route.name === 'new') return 'New change · osq';
  if (route.name === 'system-part') return `${route.part} · osq`;
  if (route.name === 'docs-capability') return `${route.capability} · osq`;
  if (route.name === 'docs-adr') return `ADR ${route.number} · osq`;
  return `${MENU.find((entry) => entry.id === route.name)?.label} · osq`;
}

/**
 * The menu, as links. Home says how many things need a person once the inbox is known.
 *
 * @scenario web-inspection: Menu of the dashboard
 * @adr 020
 */
export function menuPages(waiting: number | undefined): Page[] {
  return MENU.map((entry) => ({
    ...entry,
    href: routeToHash({ name: entry.id }),
    waiting: entry.id === 'home' ? waiting : undefined,
  }));
}

/**
 * True when the documents on hand can draw this route's screen.
 *
 * @scenario web-inspection: First load of a screen
 * @adr 020
 */
export function screenReady(route: Route, documents: DashboardSnapshot): boolean {
  if (route.name === 'new') return true;
  switch (menuIdOf(route)) {
    case 'home':
      return documents.inbox !== null;
    case 'changes':
      if (route.name === 'change') return documents.change?.folderKey === route.folderKey;
      return documents.graph !== null;
    case 'system':
      return Boolean(documents.docs) && documents.graph !== null;
    case 'report':
      return documents.report !== null && documents.graph !== null;
    case 'docs':
      return Boolean(documents.docs);
  }
}
