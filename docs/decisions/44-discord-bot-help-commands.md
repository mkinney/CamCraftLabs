---
issue: 44
summary: "Discord bot: `/helpwanted`, `/report`, `/ican-help` wired to the help asks of CamCraftLabs#40; links pre-fill pick-list values checked against the forms; no token, no new dependency; `/machinability` and `/audit` left"
---

## CamCraftLabs#44 - Discord bot: wire in the help asks of CamCraftLabs#40

**Decided.**
- `/helpwanted [type] [capability] [control]`, `/report [post] [feature]` and `/ican-help [control]` are registered, because their tool (CamCraftLabs#40) is merged. They leave the not-ready list. `/machinability` (CamCraftLabs#33) and `/audit` (CamCraftLabs#19) stay on it.
- `/helpwanted` reads the open `[[ask]]` rows of `data/support/status.toml` and shows at most 5, with the id, type, post, machine, the ask in plain words and its time. It counts the rest and says to add a filter. A value that is not in the lists (type, capability, control) gets a clean refusal, not an empty list. The `control` value is a post name or an ncfacts control id, the same list as the `control` dropdown of the offer form (`App::form_controls`); autocomplete offers the same list. The `control` filter matches the post of an ask, or the `control` field when an ask has one. The ask shows its time once: the `Time:` part is left out when the text of the ask already holds it. The `capability` filter matches the `capability` field of an ask.
- Every `/helpwanted` answer says that a helper can say no and that a first run is an air cut. It sends nothing and stores nothing.
- `/support` now shows the stage of the post and a count of its open asks by type, with the `/helpwanted control:<post>` command to see them.
- `/report` and `/ican-help` answer with a link to the issue form. The link fills in only pick-list values: the post and the feature for the report form, the control for the offer form. Each value is checked against the data first, then percent-encoded. A test reads both form files, cuts out the block of each field (`post`, `feature`, `control`) and demands that every value a link can carry is an option of that block, so a changed list fails the test.
- The link base is the `repository` of the workspace manifest. A missing `repository`, or an incomplete `[[status]]` or `[[ask]]` row, is a load error, not a silent drop. The checkboxes of the offer form cannot be filled in by a link, so the ask type is not carried over.
- No new dependency.

**Why.**
- The issue says a command is added when its tool is merged and tested. CamCraftLabs#40 is merged, and its data and forms are in this repository.
- A link instead of the bot posting an issue keeps the bot free of any GitHub token (the issue: no secret in the bot) and keeps offers in their own issue, as CamCraftLabs#40 decided.
- Cutting the list at 5 keeps the answer under Discord's 2000 characters; a test checks this for the real data.

**Dropped.**
- The bot creating the issue from the command. It would need a GitHub token. Dropped.
- A pre-filled ask-type check box. GitHub does not take it from a link.
- Matching asks by machine model and by material in `/helpwanted`. The issue lists type, capability and control only. The data has both fields; a later slice can add them.
- `/machinability` and `/audit`. They need the heavy-job queue and the deferred answer. Left open on CamCraftLabs#44.

**Cost to change.** The three handlers are in `cmd_help.rs`; the registration is in `registry.rs`. A new form field needs one entry in `form_link` calls and the form-option test covers it.
