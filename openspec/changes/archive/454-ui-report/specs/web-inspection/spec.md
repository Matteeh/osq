## REMOVED Requirements

### Requirement: Delivery report visualization

**Reason**: It drew one row for every change ever made, so the report of this
project was 53,000 pixels tall and answered no question at a glance. "Report
numbers" and "Report screen" replace it. `osq report` still prints the evidence
about scope sizes and scope regressions.

**Migration**: None. The documents the dashboard reads stay as they are.

## ADDED Requirements

### Requirement: Drawn numbers
`packages/design` SHALL hold three ways to draw numbers: `Figures`, a few big
numbers with a label and a note; `Bars`, a list where the longest bar is the
biggest value; and `Columns`, counts over time with the oldest first. Every
value SHALL be written out as text next to its mark, in one color, so neither
the color nor the length is needed to read it.

#### Scenario: Figures, bars and columns drawn
- **WHEN** a figure, two bars with the sizes 4 and 1, and the weeks with 0 and 7 are drawn
- **THEN** the figure says its label, its value and its note, in that order
- **AND** each bar says its name and its value, and the second is a quarter of the first's length
- **AND** only the bar with an address is a link
- **AND** the quiet week says `0`, and its column is not drawn

### Requirement: Report numbers
The report's numbers SHALL come from pure functions over the report document
and the graph document, reading only fields both servers send. A change SHALL
count as finished when it is archived with a valid recorded time.

The headline SHALL cover the 30 newest finished changes and SHALL compare them
with the 30 before them, when there are that many: how long they took from the
first to the last, the part of tasks right on the first try, and the middle
cost and middle agent time of one change. A number built from only some of the
changes SHALL say for how many it is known. The middle time SHALL be shown only
when at least half of the changes recorded theirs. A missing number SHALL NOT
be guessed or shown as zero.

#### Scenario: Finished changes
- **WHEN** change 1 is archived on 1 December and 6 on 3 December, 2 is archived without a time, 3 with the time `someday`, 4 is active and 5 rejected
- **THEN** they are 6 and then 1

#### Scenario: The last changes in numbers
- **WHEN** 30 changes finished an hour apart, with one of their 60 tasks wrong on the first try, half of them costing $0.10 and half $0.30, and 20 minutes of work each, and the 30 before finished a day apart, with 15 of 60 tasks wrong, for $0.50 and 40 minutes each
- **THEN** the numbers are as below:

| label | value | note |
| --- | --- | --- |
| They took | 29 hours | 29 days before |
| Tasks right on the first try | 98% | 59 of 60 · 75% before |
| Building one change usually costs | $0.20 | $6.00 in all · $0.50 before |
| Agents usually work on one change for | 20 min | 40 min before |

#### Scenario: Numbers osq did not record
- **WHEN** 10 changes are finished, none recorded a cost and 4 recorded a time
- **THEN** the cost says `not reported` and `known for 0 of 10`
- **AND** the time says `not recorded` and `known for 4 of 10`
- **AND** the note says `There are too few to compare with yet.`

#### Scenario: Changes per week
- **WHEN** changes finished on 30, 28 and 27 December and on 9 and 8 November 2026
- **THEN** the columns are `9 Nov` to `28 Dec` with 1, 0, 0, 0, 0, 0, 1 and 2

#### Scenario: Why work stopped
- **WHEN** work stopped 2 times for `timeout`, 5 for `change_verify_red` and 3 for `brand_new`
- **THEN** the rows are `The whole project's check failed after this task` with 5, `brand_new` with 3 and `It ran out of time` with 2

#### Scenario: Most expensive changes
- **WHEN** change 7 cost $0.10, change 6 reported no cost and change 5 cost $0.40
- **THEN** 5 comes first with `$0.40`, then 7 with `$0.10`, and 6 is not there
- **AND** each opens its change

#### Scenario: Where the work was
- **WHEN** the newest change writes `billing` twice and `pricing` once, the next writes `pricing`, and the 31st newest writes `billing`
- **THEN** `pricing` comes first with `2 changes`, then `billing` with `1 change`
- **AND** each opens its docs page

#### Scenario: Numbers in words
- **WHEN** a number of the kind below is written for a person
- **THEN** it reads as below:

| kind | number | text |
| --- | --- | --- |
| part | 0.929 | 93% |
| part | 0.999 | 99% |
| part | 1 | 100% |
| hours | 1 | 1 hour |
| hours | 47 | 47 hours |
| hours | 48 | 2 days |
| seconds | 42 | 42 sec |
| seconds | 2100 | 35 min |
| seconds | 7500 | 2 h 5 min |
| tokens | 950 | 950 |
| tokens | 3383646984 | 3.4 billion |

### Requirement: Report screen
The report SHALL show the headline first, then how many changes finished in
each of the last eight weeks, why work stopped since the start, which of the
newest changes cost the most, and which capabilities they changed the most. A
list SHALL draw its five biggest rows and fold the others away. The totals
since the start SHALL be folded away at the end.

#### Scenario: Report in order
- **WHEN** the report is drawn for 3 finished changes and 6 reasons why work stopped
- **THEN** its headings are `Report`, `The last 3 finished changes`, `Finished each week`, `Why work stopped`, `Cost the most` and `Changed the most`, in that order
- **AND** five reasons are drawn, and the sixth is in a closed `details` that says `1 more`
- **AND** `All numbers since the start` comes last, closed

#### Scenario: Report before anything finished
- **WHEN** the report is drawn and no change is finished
- **THEN** it says `The numbers come here when the first change is finished.` and draws no bar and no column

#### Scenario: All numbers since the start
- **WHEN** the totals are drawn with 1338 tasks done, 8 unmarked, a building cost of `$109.70` that 1507 of 1554 attempts reported, and 2635560 seconds of work, 1976 a task
- **THEN** the tasks say `1,338 done` and `8 unmarked`
- **AND** the cost of building says `$109.70, reported by 1,507 of 1,554 attempts`
- **AND** the time says `732 h 6 min, 33 min a task`
- **AND** without unmarked tasks the word `unmarked` is not there
