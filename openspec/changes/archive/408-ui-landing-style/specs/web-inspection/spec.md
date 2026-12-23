## ADDED Requirements

### Requirement: Dashboard theme tokens
`packages/ui/theme/tokens.css` SHALL define every color and font family the
dashboard and the landing page share, for light and for dark. `styles.css`
SHALL import it. No file below `packages/ui/src` SHALL define one of its tokens
or contain a literal color. Every text color SHALL have a contrast of at least
4.5 to 1 against each background it is used on, in both themes.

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

### Requirement: Dashboard look
`packages/ui/src/look.css` SHALL give the dashboard the landing page's pieces.
A button SHALL be at least 44px tall with a 6px radius in the display font: a
main action filled with the accent, any other on the surface with a line
border. A card SHALL sit on the surface with a line border and an 8px radius.
Headings SHALL use the display font, and code the mono font.

#### Scenario: Main and other buttons
- **WHEN** the button rules are read
- **THEN** `.page-button` and `.action-button` have the accent background and surface text, and a plain `button` has the surface background and accent text

#### Scenario: A card keeps its notice stripe
- **WHEN** a notice with severity red, amber or grey is shown as a card
- **THEN** the card rule has no specificity, so the stripe color in `notices.css` wins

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
- **WHEN** the font faces in `packages/ui/theme/fonts.css` are read
- **THEN** they are Host Grotesk 500 and 600, IBM Plex Sans 400 and 600, and IBM Plex Mono 400, and each source is a relative path to a woff2 file that exists

### Requirement: Dashboard status palette and hierarchy
Every task status SHALL render through one status badge: a pill with a soft
background, holding a dot in the status color, then the status word.
`styles.css` SHALL map verified, dead, regressed, running and pending onto the
theme tokens, each to its own text color and soft background, none of them the
accent. Tables SHALL be left-aligned and full-width, with right-aligned tabular
numbers and a distinct header row. Headings SHALL set the hierarchy through
size and weight.

#### Scenario: Same status, every view
- **WHEN** a dead task appears on the home view and on its change page
- **THEN** both render the same badge with the word `dead`

#### Scenario: Statuses stay apart
- **WHEN** the status colors are resolved in light and in dark
- **THEN** the five text colors differ from each other and from the accent, and so do the five soft backgrounds
