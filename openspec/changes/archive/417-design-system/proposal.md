---
title: The dashboard and the landing page get one shared design system
depends_on: []
verify: pnpm verify
land: manual
try: pnpm install, then pnpm --filter @osq/design gallery, and use it with the keyboard, in greyscale and in a narrow window
features:
  reads: [metrics-and-reporting]
---
## Goal

The new server screens need components, and the landing page should run the
real app as a demo. Today the two share only colours and fonts. This change
adds `packages/design`: the shared theme, plain CSS, 25 or so React components,
and a gallery that shows each one in every state. ADR 036 gives the short rule
list the components follow, accessibility included.

No screen uses the components yet, so nothing a user sees changes. The files
were built and tried in a browser on 2026-12-28; they are in this folder's
`assets/`, and the tasks copy them.

## Verify

`pnpm verify`

It runs the typechecks, now with `packages/design`, the build, every test and
lint, now also over `packages/design`.

## Non-goals

- Moving any dashboard screen or landing page section to the components.
- The flow board, the goals page and the wizards, which are not decided.
- Browser tests in `pnpm verify`.
- Publishing the package.

## Surface

- Added: `pnpm --filter @osq/design gallery` (developer script)
- Added: ADR 036, design system (`decisions/036-design-system.md`)

## Decisions

- ADR 013: nothing changes in what the server binds or accepts.
- ADR 019: the Start planning button is not touched.
- ADR 020: no dashboard screen changes. The components follow the same split: pure logic in a `*-model.ts` file, and a component only draws.

## Assumptions

- `react-aria-components` 1.23.0 is added for the menu only. It is a dependency of the private workspace, not of the published `@matteeh/osq`.
- The capability `web-inspection` owns `packages/design`, because an ADR cannot name a capability before it has landed. It can be split out later.
- `docs/src/styles/tokens.css` changes its one import path. The site's host builds `docs/` from a full checkout, as it does today.
- The task needs the network once, for `pnpm install` to fetch React Aria.

## Contract

The exact text is in `specs/web-inspection/spec.md`.

## Human steps

### Before approval

None

### After landing

- Run `pnpm install` in the main checkout, so `pnpm verify` finds the new workspace's packages.

## Delta

- `specs/web-inspection/spec.md`: adds "Shared design components", "Design source rules" and "Design gallery"; modifies "Static UI boundary", "Code ownership" and "Dashboard theme tokens" for the new folder and `--edge`.

No file is shared by two tasks.
