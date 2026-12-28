---
status: accepted
applies_to: [web-inspection]
rule: Shared look and components live in packages/design; native HTML first, React Aria for widgets; no meaning by colour alone; the gallery shows every state.
checks:
  - tests/design-system.test.tsx
---
# 036. Design system

Date: 2026-12-28

## Status

Accepted

## Context

The landing page and the dashboard share colours and fonts, but each writes
its own buttons, pills and cards. The landing page should also run the real
app as a demo, so the two need the same components, not copies that look alike.
The components must work for people who use a keyboard, a screen reader, or do
not see colour well: WCAG 2.2 level AA is the target.

## Decision

1. **Three layers, one folder.** `packages/design` holds the theme (tokens and
   fonts), plain CSS classes, and React components. A page that needs only the
   look uses the first two and ships no React. The landing page loads the
   React layer only for a live demo. Screens stay in `packages/ui`.
2. **Native HTML first.** Buttons, links, fields, radio buttons, `<details>`
   and `<dialog>` are used as they are. React Aria Components is used where
   HTML has no such widget: menus now; later comboboxes, a command palette,
   tooltips. No keyboard handling for such a widget is written by hand.
3. **Eight rules for a component.**
   1. Something you press is a `<button>` or a link, never a `<div>`, and never
      inside another one.
   2. If removing the colour loses information, add a word or an icon.
   3. Text has a contrast of 4.5 to 1. Field borders, icons that carry meaning
      and focus rings have 3 to 1.
   4. Everything works with the keyboard, focus is visible, and it goes back
      to where it was when a panel or menu closes.
   5. What you press is at least 44 px high.
   6. Movement stops within five seconds and is off under reduced motion.
   7. Every field, icon button and state has a name in words.
   8. It uses the shared sizes and colours, draws only the data it is given,
      and appears in the gallery in every state.
4. **Tools check what they can.** The linter's accessibility rules and
   `tests/design-system.test.tsx` cover rules 1, 2, 7 and 8 in part, and
   `tests/ui-status-theme.test.tsx` covers contrast. For the rest, whoever adds
   a component opens the gallery, turns it greyscale and uses it with the
   keyboard. There is no form to fill in and no extra approval.

## Consequences

- React Aria's menu adds about 150 KB to a page that uses it, about 48 KB
  compressed. The dashboard has room for it under its 1,000,000 bytes.
- ADR 020 still governs the screens. It bans state libraries, not this one.
- The dashboard's screens and the landing page move over one at a time, each
  in its own change. Until then they keep their own CSS.
- A colour of the landing page is edited in `packages/design/theme/tokens.css`.

## Rejected

- **React Aria for every component.** A native button, field or dialog already
  does the job, and it would put React on pages that need only the look.
- **No library at all.** The menu written by hand for the draft missed the
  arrow keys and Escape, and the automatic accessibility check did not notice.
- **Keeping the components in `packages/ui`.** The landing page could then not
  show the real app without reaching into the dashboard.
- **Browser tests for accessibility.** They need a browser on every machine
  that verifies. Add them when a fault gets through that they would have caught.
