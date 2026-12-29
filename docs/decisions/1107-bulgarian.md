---
issue: 1107
summary: "Bulgarian completes both Moldability catalogs; форма is only the mold and a shape is геометрия, a gate is впуск and the ingate of a casting захранващ леяк; one word per thing in senses/bg.json"
---

<!-- provenance: decision record for the Bulgarian Moldability catalogs (CamCraftLabs#1107); our own text. -->
## CamCraftLabs#1107 - Moldability in Bulgarian

The format, the checks and the review of a catalog are decided in [1107-moldability-locales.md](1107-moldability-locales.md).
This file records what the Bulgarian PR adds.

**Decided.**

- *Words* are in `scripts/plugin-text/senses/bg.json`. A word that both plugins use is that of Machinability
  (`words/bg.json`): a finding is a *забележка*, the severity note an *указание*, costly *скъпо*.
- *"Форма" is only the mold.* A shape is a *геометрия* or a *контур*, so that no text can mean both.
- *Five channels have five words*: gate *впуск*, runner *разпределителен канал*, sprue *централен леяк* (in a casting
  *вертикален леяк*), ingate *захранващ леяк*, riser *мъртва глава*. The glossary's *впускателен отвор* for the gate is the
  same thing in two words; the short one stays right in a compound (*точков впуск*, *тунелен впуск*).
- *A cavity of the mold is a "формовъчна кухина"*: *кухина* alone is also a hollow of the part, whose faces are inside
  faces with another draft limit.
- *To freeze is "застивам" and to cure "втвърдявам се"*, because a text on silicone or epoxy means the second.
- *Filled values* get no article and no ending, and a count that can be 1 or more stands apart (*забележки: {n}*).
- *Numbers* keep the decimal point, as in every other catalog.
- *`tests/shop_words` gets four Bulgarian rows* (gate, sprue, runner, ejector): the glossary has phrases whose first word
  changes with the article, and its ejector is the whole system, where the plugin names the pin.

**Why.** Bulgarian is the next language of the issue: Machinability has it since #1568.

**Dropped.** *Пресформа* for a mold, a word of the trade that the glossary does not have. *Номинална стена* for the nominal
wall: the number is a thickness, *номинална дебелина на стената*.

**Cost to change.** A native speaker's correction edits the text and marks it `reviewed`, and the tool never replaces
such a text. Two foundry words need a founder's eye first: *жеребейка* (chaplet) and *знак* (core print).
