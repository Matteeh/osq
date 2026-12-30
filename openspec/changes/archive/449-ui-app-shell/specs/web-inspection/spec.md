## ADDED Requirements

### Requirement: App shell
`AppShell` in `packages/design` SHALL draw the frame around every page: a bar
with the brand, the menu and one place for a button, then the page. In a box of
680px or narrower the menu SHALL move to the bottom, with an icon over each
word. A menu entry with an `href` SHALL be a plain link, so it opens in a new
tab as any link does. The open page's entry SHALL be marked for a screen
reader, and an entry with waiting things SHALL say how many.

In the app the window SHALL scroll while the bar, the phone's menu and a
page's own button bar stay in view. With `embedded` the shell SHALL fill the
box it is in and scroll inside it.

#### Scenario: Shell with links
- **WHEN** it draws `Home`, which is open and has 3 waiting things, and `Changes`, both with an `href`
- **THEN** the bar and the phone menu each hold two links and no button
- **AND** the `Home` link alone has `aria-current="page"` and says `3 need you`
- **AND** the page is a `main` and the shell has the class `window`

#### Scenario: Shell in a box
- **WHEN** it draws the same entries without an `href`, with `embedded`
- **THEN** its menu entries are buttons, it has no `main` and no class `window`

### Requirement: Dashboard frame
Every dashboard screen SHALL be drawn inside `AppShell`, with the title `osq`,
the server's name when there is one, and a `Refresh` button. A change's page
SHALL belong to `Changes` in the menu, and every docs page to `Docs`. `Home`
SHALL say how many things need a person once the inbox has been read. The
browser tab's title SHALL name what is open, and opening a page SHALL start at
its top.

A screen that has nothing to draw yet SHALL say `Loading…`. One that already
has its documents SHALL stay while they are read again. When drawing a screen
fails, only that screen SHALL be replaced by a message, and the menu and every
other screen SHALL keep working. The screen SHALL get another try each time its
documents are read again. No screen SHALL make the page scroll sideways at 360
pixels.

#### Scenario: Menu of the dashboard
- **WHEN** the menu is built while 4 things need a person
- **THEN** the entries are `Home` at `#/`, `Changes` at `#/changes`, `Report` at `#/report`, `Graph` at `#/graph` and `Docs` at `#/docs`, in that order
- **AND** only `Home` carries the 4

#### Scenario: Menu entry and title of a route
- **WHEN** the address below is open
- **THEN** the menu marks this entry and the tab has this title:

| address | entry | title |
| --- | --- | --- |
| `#/` | `Home` | `Home · osq` |
| `#/changes` | `Changes` | `Changes · osq` |
| `#/changes/445-ui-home-loop` | `Changes` | `445-ui-home-loop · osq` |
| `#/report` | `Report` | `Report · osq` |
| `#/graph` | `Graph` | `Graph · osq` |
| `#/docs` | `Docs` | `Docs · osq` |
| `#/docs/capabilities/pricing` | `Docs` | `pricing · osq` |
| `#/docs/adrs/020` | `Docs` | `ADR 020 · osq` |

#### Scenario: First load of a screen
- **WHEN** home is opened, then read again, then done
- **THEN** before the inbox is there, the page says `Loading…` and nothing else
- **AND** while it is read again, the screen stays and the button says `Refreshing…`
- **AND** afterwards the button says `Refresh`

#### Scenario: A screen that breaks
- **WHEN** drawing a screen fails with the error `no title`
- **THEN** the screen is replaced by an alert with `This screen could not be shown`, the error text and a `Try again` button
- **AND** without an error the screen is drawn as it is
- **AND** new documents give the screen another try, and the same ones do not
