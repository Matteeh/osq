## ADDED Requirements

### Requirement: Talk with the planner
A change's page SHALL hold the conversation with the planner while a planner can
start or runs for the change, and the server keeps one at
`/api/changes/<change>/talk`. Sending a message SHALL start one planner run with
the message as its notes, through the `plan` tap, and the page SHALL show the
planner's answer when it comes. A server without a conversation SHALL leave the
page as it is, with no error.

#### Scenario: Talk drawn
- **WHEN** a person wrote `Make it small` and the planner answered `It is **one task** now.`
- **THEN** each message has its writer, `You` or `Planner`, its time and its text, in order
- **AND** what the planner wrote is drawn as written text
- **AND** below them is a field named `Your message`, with `Send` off until something is written

#### Scenario: Plan that fails lint
- **WHEN** the last planner run left a plan that fails `osq lint`
- **THEN** the conversation says so below the last message
- **AND** without such a line it says nothing about the run

#### Scenario: Planner at work
- **WHEN** the planner runs for the change
- **THEN** it says that the planner is working and that you can leave the page
- **AND** the messages stay and there is no field

#### Scenario: No talk
- **WHEN** the server keeps no conversation, or no planner can start or runs for the change
- **THEN** there is no conversation on the page

#### Scenario: Message sent
- **WHEN** a message `Smaller` is sent, and `Start planning` is tapped
- **THEN** the tap is a plan with the message as its notes
- **AND** Start planning sends a plan without notes

#### Scenario: Reading the talk
- **WHEN** the conversation of `001-demo` is read from a server with the project `shop`
- **THEN** it asks for `changes/001-demo/talk` and gives the messages
- **AND** a server that refuses, answers something else or cannot be reached gives none
