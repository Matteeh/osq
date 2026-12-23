---
title: The dashboard looks like the landing page
depends_on: []
verify: pnpm verify
land: manual
try: pnpm build, then node dist/cli/bin.js serve --open, and look at Home, a change, Report and Graph in light and dark
features:
  reads:
    - metrics-and-reporting
---
## Goal

The server and its UI are key to osq, but the dashboard still has its own blue
and grey palette and system fonts, so it looks like a different product from
the landing page. This change gives both one set of tokens and gives the
dashboard the landing page's fonts, cards, pills, buttons and headings. The
Rust server will serve this same UI later, so nothing here is thrown away.

The look was built and viewed in a scratch copy on 2026-12-23, in light and
dark. The files it proved are in this folder's `assets/`, and the tasks copy
them. The fonts are stored there as base64 text.

## Verify

`pnpm verify`

It runs both typechecks, the build, every test and lint on the final tree,
including the new `tests/ui-status-theme.test.tsx` and `tests/ui-look.test.tsx`.

## Non-goals

- New screens, new layout, or new data and endpoints in the TypeScript server.
- A UI component library, a CSS framework or a new dependency.
- Changing how the landing page looks.
- A theme switch. The dashboard follows the system setting, as today.
- Updating `docs/designs/change-page.html` to the new colors.

## Surface

- Changed: the dashboard's colors, fonts, buttons, status badges and cards (look only)

## Decisions

- ADR 013: nothing changes in what the server binds or accepts; the fonts are same-origin files.
- ADR 019: the Start planning button changes look only.
- ADR 020: colors still come from the tokens in `styles.css`, which now imports them from `packages/ui/theme/`. No component gains logic, and no package is added.

## Assumptions

- The shared token file lives in `packages/ui/theme/tokens.css`, and `docs/src/styles/tokens.css` becomes one import of it. Editing a landing page color then means editing a file osq governs, through a change, not directly on main.
- The site's host builds `docs/` from a full checkout, so the import can reach `packages/ui/`. The landing page built this way in a scratch copy on 2026-12-23; the host itself was not tried.
- No test fails if `docs/` later defines its own copy of a token, because osq never pins `docs/`. The test covers the dashboard side only.
- `regressed` gets a new amber pair, because today's orange is nearly the rust accent. The landing page does not use it.
- The fonts are the latin subset. Other scripts fall back to the system font.
- About 120 KB of fonts and licences is added, for about 437 KB staged of the 1,000,000 bytes allowed.

## Contract

The exact text is in `specs/web-inspection/spec.md`: one added requirement for
the tokens, one for the look, and two changed ones, for the fonts and for the
status palette.

## Human steps

### Before approval

None

### After landing

None

## Delta

- `specs/web-inspection/spec.md`: adds "Dashboard theme tokens" and "Dashboard look"; modifies "Static UI boundary" and "Dashboard status palette and hierarchy".

Tasks 1 and 2 share `packages/ui/src/styles.css`, `packages/ui/src/change/actions.css`,
`packages/ui/src/change/page.css`, `packages/ui/src/change/notices.css` and
`packages/ui/src/server/server.css`. Task 2 runs last.
