# web-inspection

## MODIFIED Requirements

### Requirement: Dashboard frame
Every dashboard screen SHALL be drawn inside `AppShell`, with the title `osq`,
the server's name when there is one, a `Refresh` button and the button of "New
change". A change's page and the form for a new one
SHALL belong to `Changes` in the menu, the page of a part to `System`, and every
docs page to `Docs`. `Home`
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
- **THEN** the entries are `Home` at `#/`, `Changes` at `#/changes`, `System` at `#/system`, `Report` at `#/report` and `Docs` at `#/docs`, in that order
- **AND** only `Home` carries the 4

#### Scenario: Menu entry and title of a route
- **WHEN** the address below is open
- **THEN** the menu marks this entry and the tab has this title:

| address | entry | title |
| --- | --- | --- |
| `#/` | `Home` | `Home · osq` |
| `#/changes` | `Changes` | `Changes · osq` |
| `#/changes/445-ui-home-loop` | `Changes` | `445-ui-home-loop · osq` |
| `#/new` | `Changes` | `New change · osq` |
| `#/system` | `System` | `System · osq` |
| `#/system/pricing` | `System` | `pricing · osq` |
| `#/report` | `Report` | `Report · osq` |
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

## ADDED Requirements

### Requirement: New change
A person SHALL be able to start a change from the dashboard. Every screen's bar
SHALL have a link `New change` to the form at `#/new`, except on the form and in a static
export, which cannot write. The form asks for a name and for what should be
different, in the person's own words, and keeps both while they look at another
page.

`Start planning` SHALL post the draft to `/api/new-change` with the token that a
GET of it gives, then tap `plan` for the new change when its actions offer it,
and open the change's page. A planner that does not start is no failure, because
the change is there and its page says what to do next. When the change does not
start, the form SHALL keep the draft and say why.

Home SHALL say how a change starts while the project has none.

#### Scenario: New change button
- **WHEN** the dashboard is drawn with a way to start a change, on home and on `#/new`, and without one
- **THEN** the bar has a link `New change` to `#/new`
- **AND** the form itself and a static export have none
- **AND** the form of a static export says it is for reading only

#### Scenario: New change form
- **WHEN** the form is drawn empty, and with the name `Dark mode` and the text `I read at night.`
- **THEN** it has the fields `Name` and `What should be different?`
- **AND** `Start planning` is off while it is empty and on with the draft
- **AND** the draft is in the fields

#### Scenario: A draft that is ready
- **WHEN** the form holds the name and text below
- **THEN** the form can be sent, or the name says why not:

| name | text | ready | says |
| --- | --- | --- | --- |
| `Dark mode` | `I read at night.` | yes | `` |
| `Ä1` | `I read at night.` | no | `Use at least one letter from a to z.` |
| `Dark mode` | ` ` | no | `` |
| ` ` | `I read at night.` | no | `` |

#### Scenario: A change started from the form
- **WHEN** the draft is sent from a page below `/p/box`, to a server whose new change offers `plan`, to one whose new change offers nothing, and to one that cannot read its actions
- **THEN** it posts the draft with the token, taps `plan` and gives the folder
- **AND** without that action it taps nothing and gives the folder
- **AND** a planner that fails to start still gives the folder

#### Scenario: A change that did not start
- **WHEN** the server refuses the draft with a text, answers without one, or has no such route
- **THEN** the error is the server's text
- **AND** without a text it is the status
- **AND** a server without the route says to update osq

#### Scenario: Home of a new project
- **WHEN** home is drawn for a project with no changes, and before the changes are read
- **THEN** home says how a change starts
- **AND** before the changes are read it does not

#### Scenario: An update while a change opens
- **WHEN** a change's page is opened and an update of the project arrives before the change has been read
- **THEN** the page has its change, whichever answer came first
