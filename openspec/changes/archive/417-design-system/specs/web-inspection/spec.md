## ADDED Requirements

### Requirement: Shared design components
`packages/design` SHALL be a private pnpm workspace that holds what the
dashboard and the landing page share: `theme/` for tokens and fonts, `css/` for
the look, `icons.ts`, and `react/` for components. `react-aria-components`
SHALL be its only runtime dependency besides React.

#### Scenario: Design dependencies
- **WHEN** `packages/design/package.json` is read
- **THEN** it is private, and `react-aria-components` is its only entry in `dependencies`

### Requirement: Design source rules
A stylesheet below `packages/design/css` SHALL style only classes that start
with `osq`, so it cannot change a page it is added to. A component SHALL draw
the plain data it is given and SHALL NOT fetch, subscribe or start a repeating
timer. Each file SHALL have at most 250 lines, no raw color outside `theme/`
and `css/scale.css`, and no movement that never stops.

#### Scenario: Design sources keep the rules
- **WHEN** the files below `packages/design/css` and `packages/design/react` are scanned
- **THEN** none is over 250 lines, holds a raw color, moves forever, fetches, or styles anything but an `osq` class

### Requirement: Design gallery
`packages/design/gallery` SHALL show every component with sample data, and a
switch that turns it greyscale. `pnpm --filter @osq/design gallery` SHALL open
it. It SHALL NOT be part of `ui/dist`.

#### Scenario: Every component is in the gallery
- **WHEN** the components exported from `packages/design/react` are compared with the gallery's sources
- **THEN** each component is used there

#### Scenario: Controls have names
- **WHEN** the gallery is rendered to HTML
- **THEN** every field has a label, every button has words or an `aria-label`, and no button is inside another

#### Scenario: A state is said in words
- **WHEN** a task list draws `A task` in the state below
- **THEN** its text without markup is as below:

| state | text |
| --- | --- |
| waiting | A task, waiting |
| running | A task, running |
| done | A task, done |
| failed | A task, failed |

## MODIFIED Requirements

### Requirement: Static UI boundary
Production assets SHALL be served only from the package-root directory returned
by `resolveUiDir()`. Resolution SHALL decode paths safely, require the resolved
regular file to remain within that directory, reject traversal and directory
listing, and serve established content types. `/` and `/index.html` SHALL
return the hash-routed application shell. The index SHALL revalidate while
fingerprinted assets MAY use immutable caching.

The HTML response SHALL use a self-only content security policy compatible
with the generated build. The application SHALL bundle its fonts, with their
licence texts, as its own files, SHALL use same-origin APIs, and SHALL make no
external request.

#### Scenario: Packaged index
- **WHEN** a consumer requests `/` from an installed package
- **THEN** the server returns the staged index and its same-origin fingerprinted assets with correct types

#### Scenario: Static path escape
- **WHEN** an encoded or literal path would leave `ui/dist`
- **THEN** static serving rejects it without disclosing a file or directory listing

#### Scenario: Bundled fonts
- **WHEN** the font faces in `packages/design/theme/fonts.css` are read
- **THEN** they are Host Grotesk 500 and 600, IBM Plex Sans 400 and 600, and IBM Plex Mono 400, and each source is a relative path to a woff2 file that exists

### Requirement: Code ownership
<!-- source: src/core/web/**, packages/ui/**, packages/design/**, tests/serve*.test.ts, tests/web*.test.ts, tests/ui*.test.ts, tests/design*.test.tsx, tests/fixtures/web/** -->
The Web Inspection capability SHALL own read-only web document composition,
HTTP routing and static delivery, SSE invalidation, the browser application,
the design system it shares with the landing page, and their focused fixtures and tests. CLI command registration, public
configuration, root workspace packaging, and release smoke coverage SHALL
remain owned by CLI Foundation. Existing report, inbox, show, parser, scope,
state, and planning modules SHALL remain authoritative for their established
contracts and SHALL not depend on Web Inspection.

#### Scenario: Codebase ownership boundaries
- **WHEN** ownership is resolved for dashboard core or browser files
- **THEN** `src/core/web/**`, `packages/ui/**`, `packages/design/**`, focused web tests, and web fixtures map to web-inspection while existing core capabilities retain their dependency direction

### Requirement: Dashboard theme tokens
`packages/design/theme/tokens.css` SHALL define every color and font family the
dashboard and the landing page share, for light and for dark. `styles.css`
SHALL import it. No file below `packages/ui/src` SHALL define one of its tokens
or contain a literal color. Every text color SHALL have a contrast of at least
4.5 to 1 against each background it is used on, in both themes. `--edge`, the
border of a field, SHALL have at least 3 to 1.

#### Scenario: One copy of each token
- **WHEN** the sources below `packages/ui/src` are scanned
- **THEN** none defines a token of `tokens.css`, and none contains a hex, `rgb(` or `hsl(` color

#### Scenario: Both themes are complete
- **WHEN** `tokens.css` is read
- **THEN** each color token has a light value and a dark value, and the system dark block and the `data-theme` dark block are equal

#### Scenario: Readable contrast
- **WHEN** the contrast of each pair below is computed in light and in dark
- **THEN** each is at least 4.5

| text | background |
| --- | --- |
| `--fg` | `--bg` |
| `--fg` | `--surface` |
| `--muted` | `--bg` |
| `--muted` | `--surface` |
| `--accent` | `--bg` |
| `--accent` | `--surface` |
| `--surface` | `--accent` |
| `--surface` | `--accent-hover` |
| `--green-fg` | `--green` |
| `--red-fg` | `--red` |
| `--amber-fg` | `--amber` |
| `--blue-fg` | `--blue` |
| `--pill-fg` | `--pill` |
| `--red-fg` | `--bg` |
| `--red-fg` | `--surface` |
| `--amber-fg` | `--bg` |
| `--amber-fg` | `--surface` |

#### Scenario: Field borders can be seen
- **WHEN** the contrast of `--edge` against `--bg` and `--surface` is computed in light and in dark
- **THEN** each is at least 3
