---
queue_item: ui-landing-style
queue_hash: sha256:aeedbf5618fa61913776898810dff3b0cba8e839e580aa147bc1783fd7b26784
planner: null
date: 2026-12-22
---

### Goal

Decided with the human on 2026-12-23: the server and its UI are key to osq, and the dashboard takes the landing page's styling, so osq looks like one product.

### Context

- The landing page is the Astro site in `docs/`. Its look is in `docs/src/styles/tokens.css` (rust orange on warm neutrals, light and dark, status colors kept apart from the accent) and `docs/src/styles/global.css` (cards, pills, buttons, headings). Fonts are Host Grotesk for headings and controls, IBM Plex Sans for reading and IBM Plex Mono for code.
- The dashboard in `packages/ui` has its own blue and grey palette in `packages/ui/src/styles.css`, used through CSS variables, plus some hardcoded colors.
- The `web-inspection` requirement "Static UI boundary" says the application uses system fonts. "Frontend dependency and size boundaries" allows no external asset and at most 1,000,000 bytes staged; `ui/dist` was about 328 KB on 2026-12-23. "Dashboard status palette and hierarchy" fixes the status palette.
- `docs/designs/change-page.html`, the Change page design from October, uses the old palette. Its layout stands, its colors do not.
- The Rust server will serve this same UI later, so nothing here is thrown away.

### Requirements

- One token file holds the colors and font families, and both the landing page and the dashboard use it. A test fails when either defines its own copy of a shared token.
- The dashboard bundles the three font families as its own files, only the weights it uses, served from the same origin. It still makes no external request and stays within the size limit.
- Every dashboard screen uses the shared tokens. No component has a hardcoded color.
- Cards, status pills, buttons and headings look like the landing page's, in light and dark.
- The five task statuses stay distinct from each other and from the accent, and still show the status word.
- Text and controls keep readable contrast in both themes, checked by a test on the token pairs in use.

### Non-goals

- New screens, new layout, or new data and endpoints in the TypeScript server.
- A UI component library or a CSS framework.
- Changing how the landing page looks.
