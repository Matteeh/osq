/** Icons as plain path data, so an Astro page and a React component draw the same ones. 24 x 24, stroked. */
const circle = (x: number, y: number, r: number): string =>
  `M${x - r} ${y}a${r} ${r} 0 1 0 ${2 * r} 0a${r} ${r} 0 1 0 ${-2 * r} 0`;
const rect = (x: number, y: number, w: number, h: number, r: number): string =>
  `M${x + r} ${y}h${w - 2 * r}a${r} ${r} 0 0 1 ${r} ${r}v${h - 2 * r}a${r} ${r} 0 0 1 ${-r} ${r}h${2 * r - w}a${r} ${r} 0 0 1 ${-r} ${-r}v${2 * r - h}a${r} ${r} 0 0 1 ${r} ${-r}`;

export const icons = {
  home: 'M4 11l8-7 8 7v9h-5v-6H9v6H4z',
  list: 'M8 6h12M8 12h12M8 18h12M4 6v.01M4 12v.01M4 18v.01',
  chart: 'M4 20h16M7 16v-5M12 16V6M17 16V9',
  book: 'M5 18V6a2 2 0 0 1 2-2h12v16H7a2 2 0 0 1 0-4h12',
  globe: `${circle(12, 12, 9)}M3 12h18M12 3c3 3 3 15 0 18M12 3c-3 3-3 15 0 18`,
  shield: 'M12 3l8 3v6c0 5-4 8-8 9-4-1-8-4-8-9V6zM9 12l2 2 4-4',
  clock: `${circle(12, 12, 9)}M12 7v5l3 2`,
  inbox: 'M4 13l3-8h10l3 8v6H4zM4 13h5l1 3h4l1-3h5',
  terminal: `${rect(3, 4, 18, 16, 2)}M7 9l3 3-3 3M13 15h4`,
  logic: `${circle(12, 12, 3)}M12 3v4M12 17v4M3 12h4M17 12h4M6 6l2.5 2.5M15.5 15.5L18 18M18 6l-2.5 2.5M8.5 15.5L6 18`,
  database:
    'M4 6a8 3 0 1 0 16 0a8 3 0 1 0-16 0v12c0 1.7 3.6 3 8 3s8-1.3 8-3V6M4 12c0 1.7 3.6 3 8 3s8-1.3 8-3',
  bolt: 'M13 3L5 14h6l-1 7 8-11h-6z',
  queue: `${rect(3, 8, 5, 8, 1)}${rect(10, 8, 5, 8, 1)}M18 12h4M20 10l2 2-2 2`,
  wave: 'M3 8c3-3 6 3 9 0s6 3 9 0M3 15c3-3 6 3 9 0s6 3 9 0',
  plug: 'M9 3v5M15 3v5M6 8h12v3a6 6 0 0 1-12 0zM12 17v4',
  file: 'M6 3h8l4 4v14H6zM14 3v4h4M9 12h6M9 16h6',
  folder: 'M3 6h6l2 2h10v11H3z',
  git: `${circle(6, 6, 2.5)}${circle(6, 18, 2.5)}${circle(18, 8, 2.5)}M6 8.5v7M18 10.5c0 4-6 3-10 6`,
  robot: `${rect(5, 8, 14, 11, 2)}M12 8V4M9 13h.01M15 13h.01M10 16h4`,
  settings: `${circle(16, 7, 2)}${circle(8, 17, 2)}M4 7h10M18 7h2M4 17h2M10 17h10`,
  eye: `M2 12s4-7 10-7 10 7 10 7-4 7-10 7S2 12 2 12z${circle(12, 12, 3)}`,
  check: 'M5 13l4 4L19 7',
  cross: 'M6 6l12 12M18 6L6 18',
  alert: 'M12 5v9M12 19v.01',
  down: 'M6 9l6 6 6-6',
} as const;

export type IconName = keyof typeof icons;
