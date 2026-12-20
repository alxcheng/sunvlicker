# Feedback tickets

Written by the tester in the game with **F11**. One ticket = `T<NNN>.md` + `T<NNN>.png`.

- `status: open` until Claude closes it. List open ones:
  `grep -l "^status: open" qa/tickets/T*.md`
- Each ticket holds the tester's text, the screenshot (the moment F11 was
  pressed), the scene's state, and the last 200 log lines.

**Closing a ticket (Claude):** fix it, pass Claude's checks (docs/QA.md), then
fill in `## Resolution` with the date, what changed, and how it was verified,
and set `status: closed`. If the tester needs to recheck, say so in the
resolution and in chat. Closed tickets stay in the folder as history.
