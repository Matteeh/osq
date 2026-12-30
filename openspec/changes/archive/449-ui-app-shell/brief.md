---
planner: null
date: 2026-12-30
---

### Goal

Every screen of the dashboard sits in one frame that looks like the rest of the new design, has a menu that works on a phone, and keeps working when one screen breaks.

### Context

Home (445), the Changes list (424) and the Change page (432) have the new look, but the header around them is still the old one: a wide row that wraps on a phone, with no sign of what needs you. An error while drawing one screen blanks the whole page. The shared design already has an `AppShell`; the dashboard does not use it.

### Constraints

Changing page is a link. `/api` stays as it is. The server name stays in the header. The Report, Graph and Docs screens keep their content.
