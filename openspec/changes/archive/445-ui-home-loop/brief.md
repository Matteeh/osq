---
planner: null
date: 2026-12-30
---

### Goal

Home answers "what needs me now?" with the things that wait for a person first, and one picture beside it: the loop Idea, Plan, Approve, Build, Check, Land, with every open change on the step it is at.

### Context

Agreed with the human on 2026-12-30 (Notion: "Map, Flow and Agents", section "Two pictures instead of six"). The mockup is "The osq loop", its "Now" use. The Loop replaces separate Flow and Agents pages. This is the read-only first part. "Where it hurts" needs new numbers from the server and is planned on its own, and so is "Set up".

### Requirements

- Home shows the needs-you list first and the loop picture beside it, below it on a phone.
- The picture is a component of `packages/design`, so the landing page can use it later.
- It uses the documents the dashboard already gets, so it works on the TypeScript and the Rust server alike.
- UI edits show up live against a running `osq serve` during development.

### Non-goals

- New server fields or routes, and any Rust.
- Placing agents, scripts or manual gates.
- The header and the navigation.
