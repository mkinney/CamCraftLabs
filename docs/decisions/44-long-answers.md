---
issue: 44
summary: "Discord bot: the closing lines of an answer (advice, \"not kept\", the tier and air-cut warnings) are never cut; findings and facts are shown whole while they fit and the rest are counted; `/ncfact` gives the facts of every spelling of a G or M code (`G1` and `G01`)"
---

## CamCraftLabs#44 - Discord bot: long answers keep their closing lines; `/ncfact` reads every spelling of a code

**Decided.**
- The closing lines of an answer are never cut: the advice line, "was not kept" for a checked file, the tier warning of `/support`, and the air-cut warning of `/helpwanted`. Only the part before them is cut to Discord's 2000 characters.
- `/nclint`, `/audit`, `/machinability` and `/ncfact` show whole findings or facts while they fit, at most 5 findings or 10 facts, and then count every one that is not shown ("... and 5 more."). One finding that is longer than a message is cut, and the answer says so. The text is built in one place, `reply::list`.
- `/machinability` without a finding says "No findings." and no longer also "0 finding(s), most serious first."
- `/ncfact` gives the facts of every spelling of a G or M code (`G1` and `G01`), the typed spelling first, and the heading names both. For other words (a parameter such as `P0011`) the first spelling with facts still counts.
- `/support` by machine with a `feature` counts only the other reports on that feature.

**Why.**
- The issue asks that every answer about a machine or a program ends with the advice, and that the answer says the attachment is not kept. The cut removed both lines: a Haas program with eight whole X values gave three findings and a part of the fourth, and neither line.
- The count was wrong too: it counted from 5, also when the cut had removed some of the 5.
- The data holds facts under both spellings for 93 pairs of control and code on 22 controls. The bot stopped at the first spelling: `G01` on `dynapath-delta` gave 3 facts of 11.

**Dropped.**
- A second message or a file for the rest of a long answer. It needs more calls to Discord, and the person can fix the first findings and run the command again.
- One spelling in `data/ncfacts`. A fact keeps the spelling of its manual page.

**Cost to change.** `reply.rs` holds the limit, the cut and the list; a command only gives its items and its closing lines.
