## ADDED Requirements

### Requirement: Written text
The design system SHALL offer `Prose`, which draws a text written in the part
of Markdown that specs and decisions use: headings, paragraphs, lists inside
lists, tables, fenced code, `code` and **strong** words. The page's own title
is not part of the text, so `##` SHALL be an `h3` and anything deeper an `h4`.
Lines of one paragraph SHALL join, and fenced code SHALL wrap instead of
scrolling. Only a table that is too wide SHALL scroll sideways, and the
keyboard SHALL reach it. Any other markup, HTML and links included, SHALL stay
as the words it was written in. It SHALL add no package.

#### Scenario: Written text drawn
- **GIVEN** a text with the headings `## Decision` and `### Steps`, a paragraph over two lines, a numbered list from 3, a table and fenced code
- **WHEN** `Prose` draws it
- **THEN** `## Decision` is an `h3` and `### Steps` is an `h4`
- **AND** the two lines are one paragraph, with its code and its strong words marked
- **AND** the numbered list starts at 3, and its second item holds a list and a paragraph
- **AND** the table has one row of headings and one row of cells, and can be scrolled with the keyboard
- **AND** the fenced code is shown as it was written
- **AND** markup of any other kind stays as the words it was written in

### Requirement: Docs screen
The docs screen SHALL show an index, one capability or one decision, chosen by
the route. The index SHALL start with a search field, then list the
capabilities by group with their purpose, and the decisions in force, newest
first, with their rule. Decisions that a later one replaced SHALL be folded at
the end. While something is looked for, the index SHALL list only what has
every word: a capability by its name or purpose, a requirement by its name, its
SHALL sentence or its capability's name, a decision by its number, title or
rule. What is looked for SHALL still be there after opening a page and coming
back.

A capability page SHALL show the purpose, the requirements, the decisions
behind it, the newest changes to it and the files it owns. Each requirement
SHALL open to its SHALL sentence and its scenarios, each with the code and
tests that name it when the capability links its code. A page with more than
10 requirements SHALL have a field to find one. A decision page SHALL show
whether it is in force, which decision replaced it, its rule, what it applies
to and its whole text drawn with `Prose`. A name or number the docs lack SHALL
show `No such page.` and a way back.

#### Scenario: Finding in the docs
- **WHEN** these words are looked for in the docs fixture
- **THEN** each finds this:
  | words | capabilities | requirements | decisions | replaced |
  | --- | --- | --- | --- | --- |
  | | pricing, invoices | none | 004, 002, 001 | 003 |
  | tier | pricing | Volume pricing, Percentage codes | none | none |
  | pricing file | none | Code ownership | none | none |
  | INVOICE number | none | Invoice numbers | 004 | 003 |
  | code | pricing | Code ownership, Percentage codes, Code ownership | none | none |
  | zebra | none | none | none | none |
- **AND** a group with nothing found in it is left out
- **AND** on the page of `pricing`, `CODE` finds `Percentage codes` and `Code ownership`

#### Scenario: Docs index in order
- **WHEN** the index is drawn for the docs fixture
- **THEN** the search field comes first, then `billing` with `pricing`, `ungrouped` with `invoices`, and `Decisions`
- **AND** the decisions are 004, 002 and 001, in that order, each with its rule
- **AND** 003 is in a closed `details` that says `Replaced decisions: 1`
- **AND** `pricing` links to `#/docs/capabilities/pricing`
- **AND** words that nothing has give `Nothing has these words.`

#### Scenario: Capability page
- **WHEN** the page of `pricing` is drawn for the docs fixture
- **THEN** its headings are `pricing`, `Requirements: 3`, `Decisions behind it` and `Newest changes to it`, in that order
- **AND** `Volume pricing` is closed, and holds its SHALL sentence, its scenario, `quote src/pricing/quote.ts:33` and `test tests/pricing-quote.test.ts`
- **AND** change 007 links to `#/changes/007-change-7` with its goal and its date
- **AND** `Files it owns` comes last, closed, with each path
- **AND** `invoices`, whose code is not linked, shows its scenarios and no code

#### Scenario: Decision page
- **WHEN** the page of decision 003 is drawn for the docs fixture
- **THEN** it shows `Yearly Invoice Numbers`, `Decision 003`, `superseded`, `Replaced by 004`, `The rule` and the rule, in that order
- **AND** `Replaced by 004` links to `#/docs/adrs/004`
- **AND** `Applies to 1 capability` holds a link to `invoices`
- **AND** its text is drawn, with `Decision` as a heading

#### Scenario: Docs pages that are not there
- **WHEN** the pages of a capability `missing` and a decision `999` are drawn
- **THEN** both say `No such page.` and link back to `#/docs`

## REMOVED Requirements

### Requirement: Docs view

**Reason**: It listed everything as one long column of links and showed a
decision as raw text. "Docs screen" and "Written text" replace it, and nothing
it showed is lost: the code map now sits under each scenario.
