<!-- provenance: report of the full docs translation run (xlate-bs-job); made by the driver, our own text. -->
# CamCraft docs in Bosnian: full run report

**Machine translation, not natively reviewed.** Made by Claude agents; a native reader comes after.

- Source: NeoTech/Camcraft `7610d3063e`, `docs/user-guide` and `site/content`.
- Memory: `pilot/docs-full/memory/bs` (no pilot memory: it started empty).
- Pages: `pilot/docs-full/bs/user-guide` and `pilot/docs-full/bs/site` (`build --target labs`).
- **The shop terms are less certain** than in the other languages: the glossary was thin, so a word list came first (`pilot/docs-i18n/bs-wordlist.tsv`: word, source, confidence). Each page says so in its notice.
- **Later (CamCraftLabs#1223):** terms read on open public pages came into the glossary, and the pages were corrected to them. Result and counts: [data/glossary/bs-web.md](../../../data/glossary/bs-web.md). The numbers below are from the first run, against the word list; the check files beside this one are new and count only glossary terms with a source.

## Steps

1. Draft: one Claude Sonnet agent per job of about 1,500 words, with the translator rules, the glossary rows of the job, the errors that came back in earlier languages, and the English page text around the segments.
2. Refused answers went back to Sonnet once with the reason; what was still refused went to Claude Opus. What Opus could not fix stays open (counted below).
3. Full meaning read: a fresh Claude Opus reader per job read each segment beside the English for changed meaning only, and wrote corrections (class A: safety or instruction; B: other). They went through the tool's checks.
4. Pages with a warning word in English got a second read by another fresh Opus reader that saw only the final text and the English; its findings were applied the same way and are counted apart.
5. `build` and `check`. For each glossary violation that `check` reported, a fresh Opus agent either put in a glossary word that fits, or kept the text with a reason (another sense declared, or an inflection that the check does not see). Then `build` and `check` again.
6. A third meaning read by fresh Opus readers of the segments with a warning, an order, a side, a limit and the like, and a fourth read of the pages where it found a class A fault: see "Read 3" and "Read 4". Then `build` and `check` again.

The rule of the run did not ask for read 3. It was done as an extra read. Rule: when read 2 makes more than 1 class A correction in 100 warning segments, the pages with a warning word get a third read by another fresh Opus reader. Read 2: 10 class A in 5157 warning segments (0.19 in 100).

## Numbers

| Part | Segments planned | Accepted | Still refused (open) | Read 1: A / B (applied) | Read 2: A / B (applied) | Read 3: A / B (applied) | Glossary flags: fixed / kept |
|---|---:|---:|---:|---|---|---|---|
| docs/user-guide | 530 | 530 | 0 | 3 / 3 (6) | 0 / 2 (2) | 2 / 2 (4) | 0 / 20 |
| site/content | 4770 | 4770 | 0 | 32 / 49 (80) | 10 / 25 (35) | 7 / 20 (26) | 10 / 365 |

The first version of this table had 4741 accepted and 29 still refused for `site/content`. At that commit `status` already
gave 0 segments to translate and `build` left 0 in English, so no segment was open before read 3. The read 3 column has only
what the readers named; the repeats are in the next section.

## Read 3

A third meaning read (2026-12-23) by Claude Opus readers that had no part in the earlier steps. They were subagents of one
session, not separate `claude -p` runs, because that command was refused in the session.

- **What was read:** a script listed each segment whose English has a warning, a refusal or a prohibition; `only`, `not`,
  `never`, `must`, `no`, `without`, `unless`, `until`; an order word or a step; an axis; a direction or a side; a sign; a
  limit; a clamp, a jaw, a spindle, a rapid, a plunge, a retract, a clearance, a collision or a gouge. That is 3209 of the
  5271 segments with words (260 of the user guide, 2949 of the site), in 40 parts of about 80, one reader for each part, at
  most 5 at a time. Each reader had `rules.md` and a list of 24 returning errors (from the reports of the other languages,
  and usual mix-ups of shop terms), and logged for each segment the English words that carry the instruction and the Bosnian
  words that carry the same. A script checked that no segment is missing from the logs.
- **Search after the read:** a script compared all segments, listed or not, for a lost or added "only", "not", "must",
  order, side and limit, and looked for the faults that the readers had named in other segments.
- **Limits of the read:** no faults were planted to test the readers. The reader of part 7 saw lines of the reports of other
  languages about the segment that it named (`f179920751f54150`), so that finding is not independent.

| | A | B | Applied |
|---|---:|---:|---:|
| Read 3, named by the readers | 9 | 22 | 30 |
| Same faults in other segments, and other faults found by the search | 4 | 17 | 21 |
| Read 4 | 1 | 3 | 4 |

Each correction was compared with the English before it was applied; three got other words than the reader proposed. All went
through `plan` and `apply`; none was refused by the checks. Four more segments changed only so that references agree with
their headings and a punch is *žig* everywhere.

- **A, clearance as a distance:** the clamp clearance of a sheet job is how high the clamps stand above the sheet; the text
  asked for a safe distance from the clamps. Now *sigurna visina za prolaz iznad stega*. 2 segments, and 1 from the search.
  A microlift above clearance was "above the safe distance". 1 segment.
- **A, retract radius** was *radijus odmicanja* on a page where *odmicanje* is the lead-out. Now *radijus povlačenja*.
  1 segment, and 2 from the search.
- **A, leads** that must clear a wall were *prilazi*, the lead-ins only. 1 segment.
- **A, confirm the capture** of each punch was *snimanje*, a recording. Now *pridržavanje*. 1 segment.
- **A, a hole at least 0.025 mm wider than the tool** read as at most. 1 segment.
- **A, offsets** in a list of things that a person must confirm were tool offsets only. 1 segment.
- **A, machine-part collision** was narrowed to parts of the machine against each other. 1 segment.
- **A, "a low feed and rapid override"** (from the search) was a low feed and a lower rapid override. Now both overrides are
  set low. 1 segment.
- **B, EDM condition** as *uslov*, a circumstance. Now *skup parametara*. 4 segments, and 9 from the search.
- **B, clearance 25 above the stock top** as *razmak*, a gap. Now *sigurnosna visina*. 3 from the search, and the clearance
  row of the probing page and one row of the 2D page.
- **B, setup** as *postavka* where it read as a setting. Now *stezanje*. 3 segments, and one with other words.
- **B, step budget** (the STEP facet budget) as a budget of steps. 3 segments.
- **B, single ones:** an end mill as a face mill; the gauge line as the line of a scale; an "ordinary" move as "usually" a
  move; "set aside" as discarded; a lost "up"; a plunge feed of turning as axial only; a step on the part as a degree (1, and
  1 from the search); a box stock as an approximate one; from the search also a heading with "recorded" punches, lead
  settings as lead-in settings, and two offsets as tool offsets only.
- **Not applied:** *Stezanja* for *Postavke* in a link of the glossary page (`1820aaead8dcee25`). *Postavka* is a word of the
  word list, and it is the title of the page that the link opens.
- **The 3 page errors of the user guide** (references to sections of the Agie page that did not give the translated heading)
  are closed.

## Read 4

With the repeats there are 13 of class A, more than 10. So new readers read 851 segments again, in 10 parts: the segments of
the read 3 list on the 8 pages with a class A fault or a repeat of one (Agie wire EDM, SolidCraft-CamCraft MCP, command line,
machines, first 4-axis part, multi-axis operations, 2D operations, workholding), and all segments that read 3 had changed.
They had two more returning errors in their list, from read 3. All 4 findings were applied:

- **A** (`ca308e0f3f1de122`): the travel check includes the arc extremes, the farthest points of an arc; the text had the end
  points of the arcs.
- **B:** the sweeps of two outlines as retracts (`41fca171d8c727fe`); a setup as a setting on the Agie page
  (`b362be68c6ef8432`, `8f0ce782ccb99d58`).

These 4 texts were not read again by another reader. Not read a third time: the 2062 segments that the script did not list.
This is not a native review.

**For the native reader:** a setup is *postavka* in most segments and *stezanje* in others. Both are in the word list, but
*postavka* is also a setting. A dry run is *probni hod*, mostly with "na prazno" or "bez rezanja" or with the spindle off
beside it; alone it can read as a trial run. *Ravan sigurnog razmaka* (clearance plane) stays beside *sigurnosna ravan*, and a
radius is *radijus*, *poluprečnik* or *polumjer*. The meaning is right, the words are not uniform.

## Glossary flags kept, with the reason

- `docs/user-guide` dd3c71d2e0f3bb8c: "zero" here is the number 0 entered as the separation cut length, not the reference point the program measures from; "nula" is correct and "nulta tačka" would be wrong. (other sense: zero)
- `docs/user-guide` ae977f0019338907: "part" is already translated with the glossary word "dio": "na fizičkom dijelu" is its locative singular, which the checker missed.
- `docs/user-guide` c578256a19f741f1: "part" is already translated with the glossary word "dio": "preko dijela" is its genitive singular, which the checker missed.
- `docs/user-guide` 5a35deb0e96c5ddc: "parts of the plate" means portions of the plate, not a finished workpiece; the text already says "dijelovi", the regular plural of "dio", which the checker missed because the stem changes. (other sense: part)
- `docs/user-guide` 2e431e81935ac099: "dijela" in "dimenzija dijela" is the genitive of the glossary word "dio"; the checker missed the inflection.
- `docs/user-guide` 61bc533ce3f46dae: "stezi" is the dative of the glossary word "stega" (g changes to z); the checker missed the inflection.
- `docs/user-guide` 22e7eae5993d17e6: "dijela" in "izvan dijela" is the genitive of the glossary word "dio"; the checker missed the inflection.
- `docs/user-guide` eb7c2f71eaea8011: "fine obrade" in "prolaza fine obrade" is the genitive of the glossary term "fina obrada"; the checker missed the inflection.
- `docs/user-guide` 81d2c6f6d76b5bfb: "dijela" in "slobodno od dijela" is the genitive of the glossary word "dio"; the checker missed the inflection. Separate from the flag: "tj. na njemu nema reza" is a redundant addition that the English does not have.
- `docs/user-guide` c1c813219c60dc49: "dijela" is the genitive singular of the glossary word "dio"; the checker missed the inflection.
- `docs/user-guide` edb10cff640d94dc: "dijela" (used twice) is the genitive singular of the glossary word "dio"; the checker missed the inflection.
- `docs/user-guide` a1e4c53dbf2fcac3: "osi" in "na osi B" is the locative singular of the glossary word "osa"; the checker missed the inflection.
- `docs/user-guide` 3d05c6325b038b38: "brzog hoda" is the genitive singular of the glossary term "brzi hod"; the checker missed the inflection.
- `docs/user-guide` f003271c7e599d2d: "ose" in "linija ose A" is the genitive singular of the glossary word "osa"; the checker missed the inflection.
- `docs/user-guide` ea95bc3366c1cd12: axis: the text already uses "osi" (twice), the locative singular of the glossary word "osa"; the checker missed the inflection.
- `docs/user-guide` a2b31a736f72dc2b: slot: the text already uses "žljebove", the accusative plural of the glossary word "žlijeb"; the checker missed the inflection.
- `docs/user-guide` c9877f05b22cc307: "dijela" is the regular genitive singular of the glossary word "dio" (part); the checker missed the stem change dio/dijel-.
- `docs/user-guide` 06da20aef5f90b2e: "dijela" is the genitive singular of the glossary word "dio"; the checker missed the stem change.
- `docs/user-guide` ef1b136a76bb7cdf: "tog dijela" is the genitive singular of the glossary word "dio"; the checker missed the stem change.
- `docs/user-guide` c7fade81899dc8ed: "iznad dijela" is the genitive singular of the glossary word "dio"; the checker missed the stem change.
- `site/content` 7dd6874febe72654: "later parts" are the later PRs of a series, not a machined piece; the text already has "dijelovi", the regular plural of "dio", which is right here and which the checker missed. (other sense: part)
- `site/content` 2398dd336b85f1f7: Already uses the glossary word 'dio': 'dijelovi' (nominative plural) and 'dijelove' (accusative plural) are its regular inflections, which the checker missed.
- `site/content` 17a8cd6c68de28d7: Already uses the glossary word 'dio': 'dijela' in 'iznad dijela' is its regular genitive singular, which the checker missed.
- `site/content` bff33253e53c2d1a: "three parts" means sections of the system prompt, not a workpiece; the text already says "od tri dijela" (genitive of "dio"), which is correct and which the checker missed. (other sense: part)
- `site/content` 576f275d26e6988b: "dijela" is the genitive singular of the glossary word "dio"; the checker missed the inflection.
- `site/content` c59d09d2ea3acb10: "Pocket floor" is the name of an operation in the job, quoted in the prompt; it must stay as the app shows it. (other sense: pocket)
- `site/content` 03dc75ef96c37646: "no stock or part" is already "nema pripremka ili dijela"; "dijela" is the genitive singular of the glossary word "dio", which the checker missed.
- `site/content` be7e701d74710dfd: "move no axis" is already "ne pomiču nijednu osu"; "osu" is the accusative singular of the glossary word "osa", which the checker missed.
- `site/content` 603ee349f7939bc2: "part models" is already "modelima dijelova"; "dijelova" is the genitive plural of the glossary word "dio", which the checker missed.
- `site/content` c8b494c429eb8f8e: "part" is already translated with inflections of the glossary word "dio": "dijelove", "dijelovi", "dijela"; the checker missed the stem change dio/dijel-.
- `site/content` 914f381d12643817: "axis" is already translated with the glossary word "osa": "ose" in "smjer ose" is its genitive singular, which the checker missed.
- `site/content` 37987df46495070e: "3D Pocket" is the name of an operation in the app and stays in English, like Parallel, Scallop and Pencil in the same sentence; no recess in a part is meant. (other sense: pocket)
- `site/content` 09bb87512244105e: The translation already uses the glossary word: "dijelom" in "način rada s dijelom u vretenu" is the instrumental singular of "dio", which the checker missed.
- `site/content` 0a44881de2e01792: axis: the text already uses inflections of "osa" ("ose X i Y", "osu Z", "obrtnu osu") that the checker missed; zero: "rpm zero" is the number value 0 of the spindle speed, not the reference point the program measures from, so "nula" is right and "nulta tačka" would be wrong. (other sense: zero)
- `site/content` 1e29aa6053c18a2b: axis: the text already uses "osi" ("na svakoj osi"), the locative singular of "osa", which the checker missed.
- `site/content` 59b94d04b638a0a0: Already uses inflections of the glossary word "osa": "mašina s 3 ose" (3-axis machine) and "s obrtnom osom"; the other uses of "axis" are names that stay in English.
- `site/content` 79efa7162a8a2d76: Already uses inflections of the glossary word "osa": "ose mašine", "linearne ose", "obrtne ose"; the checker missed the form "ose".
- `site/content` ab0483f88f0c5313: Already uses inflections of the glossary word "osa": "za svaku osu", "granice ose", "kretanje i osu"; the checker missed the forms "osu" and "ose".
- `site/content` 432fd8fdc3779530: Already uses the glossary word osa in the genitive: 'duž ose vretena' and 'izvan ose'; the checker missed the inflection.
- `site/content` 941e86fdad4aa957: Already uses the glossary word osa in the instrumental: 's C osom' and 's Y osom'; the checker missed the inflection.
- `site/content` 90e68dba4f8f3b8e: "iznad dijela" already uses the glossary word: "dijela" is the genitive singular of "dio", which the checker missed because the stem changes; the other "Part" is an option label that stays in English.
- `site/content` 2e0889f5d8230233: "konturu dijela" already uses the glossary word: "dijela" is the genitive singular of "dio", which the checker missed because the stem changes.
- `site/content` 85edf25c2216bea5: The translation already uses the glossary word: "dijela" is the genitive singular of "dio" ("ispod dijela" = below the part).
- `site/content` 5aa079c346253963: The translation already uses the glossary word: "osom" is the instrumental singular of "osa" ("s osom A" = with an A axis).
- `site/content` 138302e2a5f1be23: axis: the text already uses the glossary word osa, inflected as 'osom' (instrumental) and 'osi' (locative); the checker missed the inflections.
- `site/content` 409e9a76e01c273d: plane: 'u XY ravni' is the locative singular of the glossary word ravan; the checker missed the inflection.
- `site/content` 75066fa64f7f4842: plane: 'ose svoje ravni' has the genitive singular of the glossary word ravan; the checker missed the inflection.
- `site/content` f480f7354b838788: "posts" is a verb here (the tap cycle is output as code, not refused), while the glossary word is the noun for the post-processor; "ispisuje se" gives the verb sense. (other sense: post)
- `site/content` 4c2fadb533901aa2: The glossary words are already there, inflected: 'brzog hoda' is the genitive of 'brzi hod', and 'osu' is the accusative of 'osa'.
- `site/content` 2ffe1b267f7fc371: 'three-axis operation' means running the machine in three axes ('rad u tri ose'), not a machining step with one tool and one strategy, so 'operacija' would be wrong. (other sense: operation)
- `site/content` 52c916162b276ca2: The glossary word is already there, inflected: 'ose' in 'hod ose' is the genitive of 'osa'.
- `site/content` e71a8ef8af910c19: Already uses the glossary word: "obratka" is the genitive singular of "obradak" (stem change d to t, fleeting a), which the checker missed.
- `site/content` c00c2936e9b8d223: Already uses the glossary word: "materijala obratka" has the genitive singular of "obradak" (stem change d to t, fleeting a), which the checker missed.
- `site/content` d32c295031486bcc: Already uses the glossary word: "s dijelom u vretenu" (part-in-spindle) has the instrumental singular of "dio" (stem dijel-), which the checker missed.
- `site/content` 4a054d76f152cba7: "dijela" is the genitive singular of the glossary word "dio"; the checker missed the inflection.
- `site/content` d3c6b09c59159f0f: "brzog hoda" is the genitive of the glossary word "brzi hod"; the checker missed the inflection.
- `site/content` 93b155ec8a7fc892: "dijelu" is the locative singular of the glossary word "dio"; the checker missed the inflection.
- `site/content` da2ebc93968269fa: "zero" is the amount nought (no remaining material), not a reference point, so "nula" is right; "Finish" occurs only in the operation name 3D Finish, which stays in English. (other sense: zero, finish)
- `site/content` 7c56774cc5a77578: Already uses the glossary word: 'dijela' (in 'savijanje dijela') is the genitive singular of 'dio'; the checker missed the inflection.
- `site/content` 0da4e07e354ebddf: Already uses the glossary word: 'dijelu' (in 'u ovom dijelu') is the locative singular of 'dio'; the checker missed the inflection.
- `site/content` 158334c20d548829: Already uses the glossary word: 'dijelova' (in 'Većina 3D dijelova') is the genitive plural of 'dio'; the checker missed the inflection.
- `site/content` 496dff56e0899025: "dijela" is the genitive singular of the glossary word "dio"; the checker missed the inflection.
- `site/content` fc8f0dfb3572334e: "ravni" in "ishodište ravni" is the genitive singular of the glossary word "ravan"; the checker missed the inflection.
- `site/content` e5d16463c530232a: The text already uses 'ravni', the genitive of the glossary word 'ravan' (ishodište ravni); the checker missed the inflection.
- `site/content` c2fd7778f261f6b2: The text already uses 'ravni', the locative and genitive of the glossary word 'ravan' (u zakrenutoj ravni, X ravni); the checker missed the inflection.
- `site/content` ee6f2feb220b36e5: Here 'clamp' is the lock of the rotary A axis and its code, not a device that presses the work down; 'stega' would be the wrong device, 'blokada ose' is right. (other sense: clamp)
- `site/content` 32d8273ac35f35f8: The text already uses 'osu', the accusative of the glossary word 'osa' (kao 4. osu); the checker missed the inflection.
- `site/content` 2fa7aa67b84747a9: The text already uses 'brzog hoda', the genitive of the glossary word 'brzi hod' (korekcijom brzog hoda); the checker missed the inflection.
- `site/content` d930ee1fd264754d: "osi A" is the locative singular of the glossary word "osa"; the checker missed the inflection.
- `site/content` 5f091a5fd41487eb: "od ose šipke" has the genitive singular of the glossary word "osa"; the checker missed the inflection.
- `site/content` 47de7fe1533581f4: "iznad ose" has the genitive singular of the glossary word "osa"; the checker missed the inflection.
- `site/content` c56444039d0aa13f: "na svojoj osi" has the locative singular of the glossary word "osa"; the checker missed the inflection.
- `site/content` f3c01d4e86fd8c94: "brzog hoda" is the genitive singular of the glossary word "brzi hod"; the checker missed the inflection.
- `site/content` 09253957241b1764: "dijela" is the genitive singular of the glossary word "dio"; the checker missed the inflection.
- `site/content` 020c7735c0ccd353: "osu" and "ose" are the accusative and genitive singular of the glossary word "osa"; the checker missed the inflections.
- `site/content` 0339f11d7a8a910e: The translation already uses the glossary word: 'ravni' (twice) is the regular genitive singular of 'ravan' (the a drops out), which the checker missed.
- `site/content` cebc4914d03fcafc: The translation already uses the glossary word: "obratka" in "iznad obratka" is the regular genitive singular of "obradak" (d becomes t before k), which the checker missed.
- `site/content` 1f714edf0da1517c: "Post" here is the name of the app command that downloads the program, next to Save and Save As, not the post-processor itself, so it stays in English as an app label. (other sense: post)
- `site/content` 45add00bfc8ea455: The text already uses the glossary word: "dijela" is the genitive singular of "dio" (part); the checker missed the inflection.
- `site/content` 0714c0f7f6d08f02: The text already uses the glossary word: "osom" (instrumental) and "ose" (genitive) are inflections of "osa" (axis); the checker missed them.
- `site/content` b87e3bfe779c19ec: "ravni" in "ravni visina" is the correct genitive plural of the glossary word "ravan" (plane); the checker missed the inflection.
- `site/content` 19c7ea17194c7234: "part" is already translated with the glossary word "dio": "vanjsku stranu dijela" has its genitive singular "dijela", which the checker missed.
- `site/content` 41e4dfb9759cb3be: "ose" is the genitive singular of the glossary word "osa"; the checker missed the inflection.
- `site/content` 7a71772b7b45c2cf: "dijela" is the genitive singular of the glossary word "dio"; the checker missed the inflection.
- `site/content` 1799bfe3087efc80: "dijela" is the genitive singular of the glossary word "dio"; the checker missed the inflection.
- `site/content` 0f04209110757918: "osu" is the accusative singular of the glossary word "osa"; the checker missed the inflection.
- `site/content` 95b675f58482cecd: "dijela" is the genitive singular of the glossary word "dio"; the checker missed the inflection.
- `site/content` c9bac8af64a3370c: "dijela" is the genitive singular of the glossary word "dio"; the checker missed the inflection.
- `site/content` 66823e41fdd0b933: "zero" is the value 0 of the Stock to leave field here, not the reference point the program measures from; "na nuli" is right and "nulta tačka" would be wrong. (other sense: zero)
- `site/content` 6b0857365a2a50d0: "dijela" is the genitive singular of the glossary word "dio"; the checker missed the inflection.
- `site/content` f2b4bd1ed5050751: "dijela" is the genitive singular of the glossary word "dio"; the checker missed the inflection.
- `site/content` cbf561c0cdd9eaae: "osu" is the accusative singular of the glossary word "osa"; the checker missed the inflection.
- `site/content` 98f9b76806200bea: "part" is already translated: "dijelove" is the accusative plural of the glossary word "dio"; the checker missed the inflection.
- `site/content` 65644cb00d177faa: "axis" is already translated: "osom" is the instrumental singular of the glossary word "osa"; the checker missed the inflection.
- `site/content` 3c524ab7c55afead: "part" is already translated: "dijela" ("Osim dijela i mašine") is the genitive singular of the glossary word "dio"; the checker missed the inflection.
- `site/content` ee2e9f16e65a27d4: "part" is already translated: "dijela" is the genitive singular of the glossary word "dio"; the checker missed the inflection.
- `site/content` 36325035b27ef48d: "dijela" is the genitive singular of the glossary word "dio"; the checker missed the inflection.
- `site/content` 1a43c6213f1316d0: "iznad dijela" uses the genitive singular of the glossary word "dio"; the checker missed the inflection.
- `site/content` a8e884195b29fddd: "nulta tačka dijela" uses the genitive singular of the glossary word "dio"; the checker missed the inflection.
- `site/content` ef9edc408c9582db: "obrtnom osom" uses the instrumental singular of the glossary word "osa"; the checker missed the inflection.
- `site/content` d3f5282af855597f: "obrtnu osu" uses the accusative singular of the glossary word "osa", and "3-osna" is its adjective; the checker missed both.
- `site/content` 035ae04bd13eac69: "po osi" uses the locative singular of the glossary word "osa"; the checker missed the inflection.
- `site/content` b548ae6077af7f1d: "nijednu osu" and "obrtne ose" use the accusative and genitive singular of the glossary word "osa"; the checker missed the inflections.
- `site/content` fda4ce7d8fff8c8b: "bez ose C" uses the genitive singular of the glossary word "osa"; the checker missed the inflection.
- `site/content` 20655e76d8c65486: axis: the text already uses 'osu', the accusative singular of the glossary word 'osa'.
- `site/content` 4b181c4b8a913e65: path: 'takes the tilted-tool path' means the branch of the check logic for a tilted tool, not a toolpath; 'putanja' would be wrong here. (other sense: path)
- `site/content` c96e69748bca0a85: part: the text already uses 'dijelu', the dative singular of the glossary word 'dio'.
- `site/content` d0ab420c2ab0b901: axis: the text already uses 'osi' and 'ose', inflections of the glossary word 'osa'.
- `site/content` 3a69f72c29ea8b60: axis: the text already uses 'obrtne ose', the genitive singular of the glossary word 'osa'.
- `site/content` fcd20f42aaa343c1: part: the text already uses 'dijelovi', the nominative plural of the glossary word 'dio'.
- `site/content` 2c33576908627e14: tilt: 'zakretna glava' is the correct shop term for a tilt-head and uses the adjective of the glossary word 'zakretanje'.
- `site/content` 38f5dd5c81be860c: part: the text already uses 'dijelu', the locative singular of the glossary word 'dio'.
- `site/content` b2e86c38ebb88c19: part: the text already uses 'dijela' ('po dužini dijela'), the genitive singular of the glossary word 'dio'.
- `site/content` 938f6407e8fc1368: axis: the text already uses 'ose', 'osu' and 'osom', inflections of the glossary word 'osa'.
- `site/content` e8de5fbcc4729470: part: the text already uses 'dijela' ('prečnik dijela'), the genitive singular of the glossary word 'dio'.
- `site/content` 7dfbdcf9778363dd: part: 'dijelu' is the dative of the glossary word 'dio'; the checker missed the inflection.
- `site/content` 443466099c73d76d: axis: 'do ose' (twice) is the genitive of the glossary word 'osa'; the checker missed the inflection.
- `site/content` 8a82a493123c9c51: part: 'Orijentacija dijela' has the genitive of the glossary word 'dio'; the checker missed the inflection.
- `site/content` 19f88b14fb9a48c3: axis: 's osom duž X' has the instrumental of the glossary word 'osa'; the checker missed the inflection.
- `site/content` e94dd814fe9dd6fb: part: 'završna obrada dijela' has the genitive of the glossary word 'dio'; the checker missed the inflection.
- `site/content` 4a211dffd50d9858: part: 'prema dijelu' is the dative of 'dio'; axis: 'kontrole za osu' is the accusative of 'osa'; the checker missed both inflections.
- `site/content` 71f76d16046ada99: axis: 'duž ose' has the genitive of the glossary word 'osa'; the checker missed the inflection.
- `site/content` 60aa002a65661d07: axis: 'na A osu' has the accusative of the glossary word 'osa'; the checker missed the inflection.
- `site/content` 93dc0a3245e76c29: axis: 'duž ose' (twice) has the genitive of the glossary word 'osa'; the checker missed the inflection.
- `site/content` 600ebe261ddaf6bf: part: 'machine part of the length' means a portion of the length, not a workpiece; 'samo dijela dužine' says that correctly. (other sense: part)
- `site/content` 0f85c6ccae42480b: axis: "duž ose" already uses the genitive singular of the glossary word "osa"; the checker missed the inflection.
- `site/content` ff38692d4ff530d3: plane: "u ravnoj ravni" already uses the locative of "ravan". pattern: here it is a decorative drawing to engrave ("šare"), not copies of a feature in a row or circle, so "niz" would be wrong. (other sense: pattern)
- `site/content` fc75b2cada990c0a: plane: "u zakrenutoj ravni" and "te ravni" are the locative and genitive of the glossary word "ravan".
- `site/content` 71760ffbbecf36f5: part: "poravnanjem dijela" already uses the genitive of the glossary word "dio".
- `site/content` 3cebcf0cc2fee6b9: workpiece: "obratka" is the genitive of the glossary word "obradak".
- `site/content` 3d0eaece08e7ebad: plane: "ishodišta ravni" uses the genitive of "ravan"; axis: "duž zakrenute ose alata" and "duž te ose" use the genitive of "osa".
- `site/content` d8f791ad203aaffa: plane: "ishodište ravni" already uses the genitive of the glossary word "ravan", next to the English field name.
- `site/content` f00a860c7febeef1: "part" is already translated with the glossary word: "dijela" in "poravnanjem dijela" is the genitive singular of "dio", which the checker missed.
- `site/content` b4a062bbf398fc17: "plane" is already translated with the glossary word: "ravni" in "ishodište ravni" is the genitive singular of "ravan", which the checker missed.
- `site/content` dcfa88055519bf91: "axis" is already translated with the glossary word: "osu" in "svaku osu" is the accusative singular of "osa", which the checker missed.
- `site/content` f89173813920858d: "sigurnosne ravni" already uses the glossary word: "ravni" is the genitive singular of "ravan".
- `site/content` de323bb2ef7269b6: "u jednoj ravni" already uses the glossary word: "ravni" is the locative singular of "ravan".
- `site/content` 106c18984a5e73ac: "ose rotacije" already uses the glossary word: "ose" is the genitive singular of "osa".
- `site/content` 2df73872f5279209: "duž prilagođene ose" already uses the glossary word: "ose" is the genitive singular of "osa".
- `site/content` a7fc9215657f2e9a: "duž ose" is the genitive singular of the glossary word "osa"; the checker missed the inflection.
- `site/content` fa5dcdbbfd4c8096: "dijelu" and "dijela" are inflections of the glossary word "dio"; the checker missed them.
- `site/content` 6b186a4f7fef14d2: All three terms stand only inside quoted messages that the program prints, and those stay in English; the senses are the glossary senses, so none is named as another sense.
- `site/content` dcaabc2dc3e9c61d: "osi", "ose" and "osu" are inflections of the glossary word "osa"; the checker missed them.
- `site/content` 7d87df8b8dc4158f: "oko ose rotacije" and "oko te ose" use the genitive of the glossary word "osa"; the checker missed it.
- `site/content` 056d9637b3e5d0ab: "u brzom hodu" is the locative of the glossary word "brzi hod"; the checker missed it.
- `site/content` 9233efdb27bb5a26: "u brzom hodu" is the locative of the glossary word "brzi hod"; the checker missed it.
- `site/content` 37bd455e4bf148e7: "do dijela" is the genitive of the glossary word "dio"; the checker missed it.
- `site/content` aa344b150a19814d: "duž njene prilagođene ose" uses the genitive of the glossary word "osa"; the checker missed it.
- `site/content` 71e24c46aabb5f14: "oko ose šipke" uses the genitive of the glossary word "osa"; the checker missed it.
- `site/content` 19a3cd4206b262a6: "na dijelu" is the locative of the glossary word "dio"; the checker missed it.
- `site/content` e82081882628cefc: "oko ose rotacije" uses the genitive of the glossary word "osa"; the checker missed it.
- `site/content` 8a5d83ac53ff7904: "iz dijela" is the genitive of the glossary word "dio"; the checker missed it.
- `site/content` c1756c39ece1e257: Already uses the glossary word: "osi" and "ose" are inflections of "osa" (na svojoj osi, oko ose šipke, oko svoje ose).
- `site/content` 8dd9a5b914592d0e: Already uses the glossary word: "ose" is the genitive of "osa" (duž prilagođene ose).
- `site/content` ab1f143fae8f2445: Already uses the glossary word: "ose" is the genitive of "osa" (položaj duž ose).
- `site/content` e3b15c30ac57f2d6: Already uses the glossary word: "dijelu" is the locative of "dio" (na tokarenom dijelu).
- `site/content` a547bea8ecfb86cf: axis: already uses the glossary word; "ose" is the genitive singular of "osa" (iznad ose).
- `site/content` 413ecf4c7f074361: part: already uses the glossary word; "dijela" is the genitive singular of "dio" (iznad dijela).
- `site/content` a52f8daf69e44973: axis: already uses the glossary word; "ose" is the genitive singular of "osa" (oko ose).
- `site/content` 33d42ced0eb80567: axis: already uses the glossary word; "ose" is the genitive singular of "osa" (iznad ose).
- `site/content` 3fdf9a286596d515: part: already uses the glossary word; "dijelu" is the locative singular of "dio" (po samom dijelu).
- `site/content` 139bac0cd1d74883: part: already uses the glossary word; "dijelu" and "dijela" are the locative and genitive singular of "dio".
- `site/content` 1346a26ae58bcab9: part: already uses the glossary word; "dijelu" is the dative singular of "dio" (prema dijelu).
- `site/content` a995d19a5102be60: axis: already uses the glossary word; "ose" is the genitive singular of "osa" (oko ose rotacije).
- `site/content` 06e6ee81edb95132: part: already uses the glossary word; "dijelu" is the locative singular of "dio" (na samom dijelu).
- `site/content` b88f85ff83eafcd6: part: already uses the glossary word; "dijelu" is the dative singular of "dio" (prema dijelu).
- `site/content` af51598d694ffbdf: axis: already uses the glossary word; "ose" is the genitive singular of "osa" (oko ose).
- `site/content` 52a29dd0ac8e3318: The translation already uses the glossary word: "zube" (twice) is the accusative plural of "zubi"; the checker missed the inflection.
- `site/content` 0f859b1308eb6589: "only part of each turn" means a portion of a revolution, not a workpiece; "samo na dijelu svakog okretaja" says this correctly. (other sense: part)
- `site/content` c4c62f9c58f59895: The translation already uses the glossary word: "osu" (accusative) and "ose" (genitive) are inflections of "osa"; the checker missed them.
- `site/content` 813fcc361470c5a0: "Stepdown" is here only the app field label (hidden in token 1) and a word in the quoted program message, both of which stay in English; the running text has only "level" (nivo). (other sense: stepdown)
- `site/content` e75477ffb53b3055: The text already uses "dijela", the genitive of the glossary word "dio".
- `site/content` 168fff8671a3b8b1: The text already uses "dijela" (genitive of "dio") and "osi" (locative of "osa").
- `site/content` 740ed85cd7160d98: The text already uses "po osi", the locative of the glossary word "osa".
- `site/content` 80396506b33abb27: The text already uses "po osi", the locative of the glossary word "osa".
- `site/content` 7e98847482455ec9: The text already uses "osi" and "osu", inflections of the glossary word "osa".
- `site/content` cc140053f71804bd: The text already uses "zube", the accusative plural of the glossary word "zubi".
- `site/content` b8b8d28feed02d6b: The text already uses "dijelu", the locative of the glossary word "dio".
- `site/content` d1636c55e8d1231b: The text already uses "po osi", the locative of the glossary word "osa".
- `site/content` 61f35e43254ed8c4: 'ose' in 'od ose' is the genitive of the glossary word 'osa'; the checker missed the inflection.
- `site/content` 00d8683a8f0bb09f: 'dijela' is the genitive of the glossary word 'dio'; the checker missed the inflection.
- `site/content` 369e3483e73cd4f5: 'na dijelu' is the locative of the glossary word 'dio'; the checker missed the inflection.
- `site/content` 16b0cd29df2e089a: 'prema dijelu' is the dative of the glossary word 'dio'; the checker missed the inflection.
- `site/content` aabcdda6ae53210c: All flagged terms stand only inside quoted program messages, which must stay in English. (other sense: end mill, tool, axis, part, axial, stepdown, radial)
- `site/content` c557a57a99a3b009: 'Ostali dijelovi' is the plural of the glossary word 'dio'; the checker missed the inflection.
- `site/content` 55ab82be6e499b77: 'na ravni' is the locative of the glossary word 'ravan'; the checker missed the inflection.
- `site/content` 26086e24b827bf65: 'na ravni' is the locative of the glossary word 'ravan'; the checker missed the inflection.
- `site/content` 70bcc2b32083d5ad: "plane" is already translated with the glossary word: "u ravni" is the regular locative singular of "ravan" (feminine i-declension), which the checker missed.
- `site/content` 2943ffab4197af76: 'dijela' in 'iza dijela' is the genitive singular of the glossary word 'dio'; the checker missed the inflection.
- `site/content` 81494ea8e8db6df1: 'obratka' in 'materijal obratka' is the genitive singular of the glossary word 'obradak'; the checker missed the inflection.
- `site/content` e9060d78ffeec60e: 'part' here is an operation's portion of the timeline, not a machined piece; 'dijela vremenske linije' says that correctly. (other sense: part)
- `site/content` 8f606668f3cf7d76: "part-side edge" is "ivice na strani dijela"; "dijela" is the genitive singular of the glossary word "dio", which the checker missed.
- `site/content` 9b112e2358d46e30: "open edge of the part" is "otvorenu ivicu dijela"; "dijela" is the genitive singular of the glossary word "dio", which the checker missed.
- `site/content` 9a430e3a638d42c3: "bevel a kept part" is "skošenje dijela koji se zadržava"; "dijela" is the genitive singular of the glossary word "dio", which the checker missed.
- `site/content` 1545a530931d1f3c: "part, stock and fixture checks" is "provjere dijela, pripremka i stezne naprave"; "dijela" is the genitive singular of the glossary word "dio", which the checker missed.
- `site/content` 65648ca585cf5bbe: "cuts" is a verb here (the operation machines a finish sequence), not the noun for one cutting action; "izvodi niz fine obrade" says this correctly, and "rez" would wrongly suggest a single cut. (other sense: cut)
- `site/content` 66da2ca559e9c792: "sigurnosne ravni" already uses the glossary word: "ravni" is the genitive singular of "ravan".
- `site/content` a331496251762211: "prema dijelu" already uses the glossary word: "dijelu" is the dative singular of "dio".
- `site/content` 9d27c1ff73afba9f: "ugao obratka" already uses the glossary word: "obratka" is the genitive singular of "obradak".
- `site/content` 0cabc366e99e122f: The English has only 'in equal parts' (equal steps towards the wall), not a workpiece; 'u jednakim koracima' is right. (other sense: part)
- `site/content` fbea8a653e42d4ed: Already uses 'dijela', the genitive of the glossary word 'dio'.
- `site/content` 34e33eb7c2d21bb5: Already uses 's brzog hoda', the genitive of the glossary word 'brzi hod'.
- `site/content` c99fde650c9fa77b: Already uses 'zidu dijela', the genitive of the glossary word 'dio'.
- `site/content` a7f2a7cefda3027d: Already uses 'oko dijela', the genitive of the glossary word 'dio'.
- `site/content` 7bd7fed5b17f82fb: Already uses 'zube', the accusative plural of the glossary word 'zubi'.
- `site/content` 0c1079e46d44e4fa: 'Entry positions (pre-drilled)' and 'Entry' are names of app fields, which stay in English; the segment has no other use of the word. (other sense: entry)
- `site/content` 26da1fef6bfa1c85: 'part' is already translated: 'oko dijela' is the genitive of the glossary word 'dio'.
- `site/content` a6371347ce0f2b23: 'Pocket' is the name of the operation, listed with 2D Adaptive and 2D Offset, and stays in English; 'part' is already translated: 'ruba dijela' is the genitive of 'dio'. (other sense: pocket)
- `site/content` 6a1e2882052e2b99: 'Pocket' is only a name here: the 'Pocket Adaptive' strategy and the Pocket operation that is tilted; names stay in English. (other sense: pocket)
- `site/content` d7fb576ccdd97105: 'part' is already translated: 'materijala dijela' is the genitive of the glossary word 'dio'.
- `site/content` d04a94c7745146ca: '2D Pocket', '3D Pocket' and 'Slot' are names of operations, not the features, and stay in English. (other sense: pocket, slot)
- `site/content` ce5d6f8385f957b9: 'plane' is already translated: 'do ravni tog nivoa' is the genitive of the glossary word 'ravan'.
- `site/content` 8e7642fdc92e10a8: 'Pocket' and '2D Pocket' are names of operations and stay in English. (other sense: pocket)
- `site/content` f70452e0366b6437: '2D or 3D Pocket' is the name of the operations in an MCP or script call and stays in English. (other sense: pocket)
- `site/content` b3a8c37f70b674b2: "zidu dijela" already uses "dijela", the genitive of the glossary word "dio"; the checker missed the inflection.
- `site/content` 28291ef12c54f905: "s dijelom" and "zida otoka ili dijela" already use the instrumental and genitive of the glossary word "dio"; the checker missed the inflection.
- `site/content` fdbc9c9a18741ff9: "Oko dijela" already uses "dijela", the genitive of the glossary word "dio"; the checker missed the inflection.
- `site/content` a47340126e21222b: "Zid dijela" and "zidu dijela" already use "dijela", the genitive of the glossary word "dio"; the checker missed the inflection.
- `site/content` 6d4d58070b8a2efc: "zidu dijela ili otoka" already uses "dijela", the genitive of the glossary word "dio"; the checker missed the inflection.
- `site/content` 15069b5d1c6b05ec: "duž zida dijela" already uses "dijela", the genitive of the glossary word "dio"; the checker missed the inflection.
- `site/content` f1d4cef1b91cab83: "unutar prstenastog dijela" already uses "dijela", the genitive of the glossary word "dio"; the checker missed the inflection.
- `site/content` d7e212cde0615013: "uz zid dijela" already uses "dijela", the genitive of the glossary word "dio"; the checker missed the inflection.
- `site/content` 3f5f13e1c21c4c0e: "zid dijela" and "zidu dijela" already use "dijela", the genitive of the glossary word "dio"; the checker missed the inflection.
- `site/content` 12514f8ba73a089e: Already uses the glossary word: "dijela" (oko dijela, zida dijela, preko dijela) is the genitive singular of "dio"; the checker missed the inflection.
- `site/content` 591e6811f41c6f24: Already uses both glossary words: "dijela" (oko dijela, do dijela) is the genitive of "dio", and "u ravni reza" (in the cut plane) has the locative of "ravan"; the checker missed the inflections.
- `site/content` 2f833d718acf5482: Already uses the glossary word: "u brzom hodu" is the locative of "brzi hod"; the checker missed the inflection.
- `site/content` 655ed7ec17bf9cc2: 'na dijelu' is the locative singular of the glossary word 'dio'; the checker missed the inflection.
- `site/content` c66bbe9b21eba010: 'provjere dijela' has the genitive singular of the glossary word 'dio'; the checker missed the inflection.
- `site/content` 0954e768dd96158f: 'sigurnosne ravni' has the genitive singular of the glossary word 'ravan'; the checker missed the inflection.
- `site/content` 846ecb0a3412f4c5: 'unutar dijela' has the genitive singular of the glossary word 'dio'; the checker missed the inflection.
- `site/content` 5ba32f13db1fc554: 'žljebovi' is the nominative plural of the glossary word 'žlijeb'; the checker missed the inflection.
- `site/content` 66e3298033a17271: 'bez 3D dijela' has the genitive singular of the glossary word 'dio'; the checker missed the inflection.
- `site/content` ec3e31df8fcb0f3c: Already uses both glossary words, inflected: 'zube' is the accusative plural of 'zubi', and 'u brzom hodu' is the locative of 'brzi hod'.
- `site/content` d5d3890bc543098f: Already uses the glossary word: 'dijela' in 'broj dijela' is the genitive of 'dio'.
- `site/content` be1c48b1afe207f6: Here 'wall allowance' is the small distance the path keeps from the wall, not stock left for a later operation; 'dodatak za obradu' would be wrong, 'razmak od zida' is right. (other sense: allowance)
- `site/content` 13fd60da58761677: Already uses the glossary word: 'dijela' in 'Z vrha dijela' is the genitive of 'dio'.
- `site/content` 99e2344c58fa34d3: Already uses the glossary word: 'dijela' in 'bez modela dijela' is the genitive of 'dio'.
- `site/content` 7ac2780302120005: "na osi" is the locative singular of the glossary word "osa"; the checker missed the inflection.
- `site/content` b28e777358247b65: "part" here means a portion of the drawing, not a finished workpiece; the text already says "drugog dijela", the genitive of "dio", which is right for this sense. (other sense: part)
- `site/content` c05a163c5986f76c: "u brzom hodu" is the locative of the glossary term "brzi hod"; the checker missed the inflection.
- `site/content` 6ad45bafcccb0e24: "u ravni reza" uses "ravni", the locative singular of the glossary word "ravan"; the checker missed the inflection.
- `site/content` e2bd03c71c1fb079: 'drill' is part of the catalog example's path name 2d/drill-overfeed, which matches the link target and stays as it is. (other sense: drill)
- `site/content` bbf42e05fbc80368: 'R ravni' is the genitive of the glossary word 'ravan'; the checker missed the inflection.
- `site/content` 385ae123edb933ef: 'R ravni' is the genitive of the glossary word 'ravan'; the checker missed the inflection.
- `site/content` 2ec17b3945effd48: 'dijela' is the genitive of 'dio' and 'brzog hoda' is the genitive of 'brzi hod'; the checker missed both inflections.
- `site/content` a6e2df2831990038: 'vremenom čekanja' is the instrumental of the glossary word 'vrijeme čekanja'; the checker missed the inflection.
- `site/content` fd7933ddaaad1f07: Already uses the glossary word: "osi" (locative) and "osu" (accusative) are inflections of "osa" that the checker missed.
- `site/content` 77db5496b885d214: Already uses the glossary word: "dijelom" is the instrumental singular of "dio", which the checker missed.
- `site/content` 197b4188d5adbc2c: "Pattern" here is the toolpath style of 3D Finish (Waterline), not copies of a feature in a row or circle; "niz" would be wrong, "obrazac" is right. (other sense: pattern)
- `site/content` 5b3fbdb4e9eb16f8: Already uses the glossary word: "dijelovi" is the nominative plural of "dio", which the checker missed.
- `site/content` d84df1c2958ef399: "na ravni" is the locative of the glossary word "ravan"; the checker missed the inflection.
- `site/content` 87ae94944d858cf1: "Part" occurs only inside the app field label "Bottom of Part Z", which stays in English. (other sense: part)
- `site/content` b4894a2e1d5c142a: "od ose" is the genitive of the glossary word "osa"; the checker missed the inflection.
- `site/content` 72c6b157eb5d8a7c: "Finish" is only in the operation name "3D Finish", which stays in English; "dijela" is the genitive of the glossary word "dio". (other sense: finish)
- `site/content` b30797e86b554c70: "Face mill" is a cutter, "čeono glodalo"; "glodalica" is the machine and "glodanje" the process, so both are wrong here. "dijela" is the genitive of the glossary word "dio". (other sense: mill)
- `site/content` d5acc7155107a00d: "Finishing pattern" is the toolpath layout on the surface ("uzorak"), not copies of a feature in a row or circle ("niz"). (other sense: pattern)
- `site/content` 7d7e16233551f7b0: "sigurne ravni" has the genitive of the glossary word "ravan"; the checker missed the inflection.
- `site/content` be1190f0425486c3: "sigurnosne ravni" (clearance plane) already uses the glossary word: "ravni" is the genitive of "ravan"; the checker missed the inflection.
- `site/content` 78c2a11365af21af: "oko dijela" (around the part) already uses the glossary word: "dijela" is the genitive of "dio"; the checker missed the inflection.
- `site/content` f85df33819f96696: "duž jedne ose, obje ose" (along one axis, both axes) already uses the glossary word: "ose" is an inflection of "osa"; the checker missed it.
- `site/content` 5a11a5be565035f9: "u dijelu" is the locative singular of the glossary word "dio" (stem dijel-); the checker missed the inflection.
- `site/content` c779be6690e7cd16: "Ravni" is the nominative plural of the glossary word "ravan"; the checker missed the inflection.
- `site/content` 58521c51c3b2a74f: "obratka" is the regular genitive singular of the glossary word "obradak"; the checker missed the inflection.
- `site/content` ed518702ab9b147e: "obratka" is the regular genitive singular of the glossary word "obradak"; the checker missed the inflection.
- `site/content` 6cbf77c803d14188: "dijela" in "konturu dijela" is the genitive singular of the glossary word "dio"; the checker missed the inflection.
- `site/content` a76562627cef0ca8: "ravni" in "u donjoj ravni" is the locative singular of the glossary word "ravan"; the checker missed the inflection.
- `site/content` f84a38ce5e6514a0: "ravni" in "od gornje ravni" and "nema ravni vodilica" is the genitive of the glossary word "ravan"; the checker missed the inflection.
- `site/content` 22b53564ba514d5d: "ravni" in "na gornjoj ravni" and "na donjoj ravni" is the locative singular of the glossary word "ravan"; the checker missed the inflection.
- `site/content` c054d8ce4837a2a2: "Cut" occurs only in the wire product name "Berco Cut", which stays as it is; no cutting action is meant. (other sense: cut)
- `site/content` b8b443d7da4f53ef: "u ravnima pripremka" already uses the glossary word: "ravnima" is the locative plural of "ravan", which the checker missed.
- `site/content` 0c9bf4c792aa867d: "dijela" is the genitive singular of the glossary word "dio"; the checker missed the inflection.
- `site/content` 08ce63707b0ccb82: "obratka" is the genitive singular of the glossary word "obradak"; the checker missed the inflection.
- `site/content` 37ef0f753da8d4fe: "Z osu" is the accusative singular of the glossary word "osa"; the checker missed the inflection.
- `site/content` 4ee216b655c191de: "poravnate s osom" has the instrumental singular of the glossary word "osa"; the checker missed the inflection.
- `site/content` 8c1bcfaf3c25142a: "milling cutter" names the tool, and its standard Bosnian name is "glodalo"; the glossary word "glodanje" is the process, not the cutter. (other sense: milling)
- `site/content` e607200b916796cb: "prilazne ravni" has the genitive singular of the glossary word "ravan"; the checker missed the inflection.
- `site/content` d791476ba5ae901b: "duž jedne ose" already uses the glossary word: "ose" is the genitive singular of "osa".
- `site/content` 38be9e9b51dd2b43: "duž jedne ose" already uses the glossary word: "ose" is the genitive singular of "osa".
- `site/content` 5862e7240ec984d7: "od dijela" already uses the glossary word: "dijela" is the genitive singular of "dio".
- `site/content` 352772e35cf07f50: "part" is already translated with the glossary word "dio": "dijela" (genitive singular of "dio") stands twice, in "odmaknut je od dijela" and "konturu dijela"; the checker missed the irregular inflection.
- `site/content` 78567176cf274d26: The whole segment is text that the program prints, so it stays in English; 'part' occurs only inside that quoted message. (other sense: part)
- `site/content` 0893372640a65315: Already uses the glossary word: 'rubu dijela' has 'dijela', the genitive of 'dio'; the checker missed the inflection.
- `site/content` e91af20278dda688: Already uses the glossary word: 'tokom vremena čekanja' is the genitive of 'vrijeme čekanja'; the checker missed the inflection.
- `site/content` 4d265cc6581a1fbf: Already uses the glossary word: 'mjerenje dijela' and 'provjera dijela' have 'dijela', the genitive of 'dio'; the checker missed the inflection.
- `site/content` 393f83b8f8b4d2a5: axis: "osu" is the accusative singular of the glossary word "osa"; the checker missed the inflection.
- `site/content` 89549f2872840243: axis: "osu" and "osi" are the accusative and locative singular of the glossary word "osa"; the checker missed the inflection.
- `site/content` cca35acc2f3c0ce4: axis: "ose" is the genitive singular of the glossary word "osa"; the checker missed the inflection.
- `site/content` a6d7f8459be411b6: axis: "osi" and "osu" are the locative and accusative singular of the glossary word "osa"; the checker missed the inflection.
- `site/content` 08761bd79afb43f8: part: "dijelu" is the dative singular of the glossary word "dio"; the checker missed the inflection.
- `site/content` 0ea00ffd73c80e46: axis: "osu" is the accusative singular of the glossary word "osa"; the checker missed the inflection.
- `site/content` 706c6e4fa5f64fde: part: "dijela" is the genitive singular of the glossary word "dio"; plane: "ravni" is the genitive singular of "ravan"; the checker missed both inflections.
- `site/content` 92f04de05b7c8275: axis: "ose" is the genitive singular of the glossary word "osa"; plane: "ravni" is the locative singular of "ravan"; the checker missed both inflections.
- `site/content` 5b086979f8bbeb99: part: "dijela" is the genitive singular of the glossary word "dio"; the checker missed the inflection.
- `site/content` 4b38ce655ea152b8: 'operation' occurs only inside the quoted program message, which stays in English; the segment ends inside that quote, so no translation can follow it. (other sense: operation)
- `site/content` c91c6ec75f1ffbf2: Already uses the glossary words in inflected form: 'osu' (osa), 'dijela' (dio), 'ravni' (ravan).
- `site/content` a8bc44d8e7734de6: Already uses the glossary words in the genitive: 'dijela' (dio), 'ravni' (ravan).
- `site/content` 874b6c88353af466: Already uses the glossary word in the genitive: 'dijela' (dio), in the translation of the quoted message.
- `site/content` 896f35fbd46d417b: Already uses the glossary word in the genitive: 'dijela' (dio), twice.
- `site/content` e8231c48e2f66858: Already uses the glossary word in inflected form: 'osu rotacije' and 'izvan ose' (osa).
- `site/content` 480bc88d36c2a633: Already uses the glossary word in the genitive: 'prolazu fine obrade' (fina obrada) for 'finish pass'.
- `site/content` 0052848801b1e5b9: Already uses the glossary words in inflected form: 'dijela' (dio), 'ravni' (ravan), 'osu' (osa).
- `site/content` c495255aad64987f: Already uses the glossary word in the genitive: 'ravni' (ravan).
- `site/content` c83e0986ea649140: Already uses the glossary word in the genitive: 'dijela' (dio).
- `site/content` bb4b3bec4b851110: "ravni odsijecanja" already uses the glossary word: "ravni" is the genitive singular of "ravan".
- `site/content` bcd9137df8421eac: "flank" here is the side face of the parting blade, which lies on the parting plane; "leđna površina" is the clearance face behind a cutting edge, so "bočna strana noža" is right. (other sense: flank)
- `site/content` 28f3ec060be600f3: "gotovog dijela" already uses the glossary word: "dijela" is the genitive singular of "dio".
- `site/content` 96efb1dfdaf2e827: "na osi" already uses the glossary word: "osi" is the locative singular of "osa".
- `site/content` fd4ed86e9b255094: "na osi" already uses the glossary word: "osi" is the locative singular of "osa".
- `site/content` c66c95d7cfbb422f: "na osi" and "izvan ose" already use the glossary word: locative and genitive singular of "osa".
- `site/content` f7fbc1e91b025612: "dijela" is the genitive singular of the glossary word "dio"; the checker missed the inflection.
- `site/content` df6efd1aa95beb28: "pored dijela" uses the genitive singular of the glossary word "dio"; the checker missed the inflection.
- `site/content` ae37eebfd0c63f6a: "s dijela" uses the genitive singular of the glossary word "dio"; the checker missed the inflection.
- `site/content` d818f5b115b9e2f9: "na C osi" uses the locative singular of the glossary word "osa"; the checker missed the inflection.
- `site/content` da320e8f344edf69: "brzog hoda" is the genitive singular of the glossary term "brzi hod"; the checker missed the inflection.
- `site/content` 3c59815d79c4d900: "na dijelu" uses the locative singular of the glossary word "dio"; the checker missed the inflection.
- `site/content` 9d919a88e1f41248: "zuba" is the genitive plural of the glossary word "zubi"; the checker missed the inflection, and "Dužina reznih zuba" correctly says length of the cutting flutes.
- `site/content` deb53d2706235388: "dijela" is the genitive singular of the glossary word "dio"; the checker missed the inflection.
- `site/content` ecf56b7664658000: "iz dijela" is the genitive singular of the glossary word "dio"; the checker missed the inflection.
- `site/content` 8bdab5749ab563fd: "s dijelom" is the instrumental singular of the glossary word "dio"; the checker missed the inflection.
- `site/content` d01bfe573e4c794b: "obrtne ose" and "obrtnu osu" are the accusative plural and singular of the glossary word "osa"; the checker missed the inflections.
- `site/content` 9c4a3e6d94edfd71: "obrtnu osu" has the accusative singular of the glossary word "osa"; the checker missed the inflection.
- `site/content` 3f9ceee688ce7e6a: "kod brzog hoda" is the genitive singular of the glossary term "brzi hod"; the checker missed the inflection.
- `site/content` c4ca0036c56756e1: part: already uses the glossary word; "dijela" is the genitive of "dio" ("pomak dijela").
- `site/content` d838af5baea7c3ef: part: already uses "dio" in the inflected forms "dijelom" and "dijela". square: a "square WCS" here is one aligned with the machine axes (origin and axis sign, no rotation), not a 90-degree relation; "okomito" would say perpendicular, so "poravnat s osama" stands. (other sense: square)
- `site/content` e1d5d4460b87120c: part: already uses the glossary word; "dijelom" is the instrumental of "dio".
- `site/content` d356c24d96262b60: rapid: already uses the glossary term; "brzog hoda" is the genitive of "brzi hod".
- `site/content` ea047c6fdb7bcfc5: part: already uses the glossary word; "dijela" is the genitive of "dio" ("kontura dijela").
- `site/content` d97fa13ffe2133d7: part: already uses the glossary word; "dijelom" is the instrumental of "dio".
- `site/content` fe0b3321e596a639: axis: already uses the glossary word; "ose" is the accusative plural of "osa" ("izmjerene ose").
- `site/content` 45f342a3558d691b: "ose" is the genitive singular of the glossary word "osa"; the checker missed the inflection.
- `site/content` d4d66ba660ed2b56: "part" here means the pieces of text joined into one output block, not a workpiece; "dijelove" (plural of "dio") is correct for that. (other sense: part)
- `site/content` fb99e07c77c4ff6b: "brzog hoda" is the genitive of the glossary term "brzi hod"; the checker missed the inflection.
- `site/content` 32d2b016fc9e9542: "dijelom" is the instrumental singular of the glossary word "dio"; the checker missed the inflection.
- `site/content` 67db7e8495228a70: "brzog hoda" is the genitive of the glossary term "brzi hod"; the checker missed the inflection.
- `site/content` c4d404003232c681: Already uses the glossary word: "dijelu" is the locative singular of "dio".
- `site/content` 5959069ec244ce13: Already uses the glossary word: "dijela" is the genitive singular of "dio".
- `site/content` 01fac2f3703a7b34: Already uses the glossary word: "zube" is the accusative plural of "zub" (nominative plural "zubi").
- `site/content` 34158fb33bbf6343: Already uses the glossary word: "osu" is the accusative singular of "osa".
- `site/content` 2d31bb98c0a88176: Already uses the glossary word: "dijelu" is the locative singular of "dio".
- `site/content` 225b08f9e930fc40: Already uses the glossary word: "dijelu" is the locative singular of "dio".
- `site/content` 698e048cf0e68b5c: Already uses the glossary word: "dijela" (twice) is the genitive singular of "dio".
- `site/content` 380a56eb9ebca521: Already uses the glossary word: "dijela" is the genitive singular of "dio".
- `site/content` 7c6779ef5b07b93a: "dijela" is the genitive singular of the glossary word "dio"; the checker missed the inflection.
- `site/content` 4bbc9bf2a18f2876: "duž ose" uses the genitive singular of the glossary word "osa"; the checker missed the inflection.
- `site/content` 621fb3269d9d284a: "nose face of the bore" is the front face at the mouth of the holder bore, not the tip of an insert or cutter, so "vrh" would be wrong; "čeona površina na ulazu u provrt" is right. (other sense: nose)
- `site/content` d440b64c08abcd5c: "duž ose" and "na osu" are the genitive and accusative singular of the glossary word "osa"; the checker missed the inflections.
- `site/content` 98a87bc4de1d7350: "duž ose" uses the genitive singular of the glossary word "osa"; the checker missed the inflection.
- `site/content` 525ce54467bac572: Already uses the glossary word: 'ravni struganja' is the genitive singular of 'ravan'.
- `site/content` c2deb704cf202243: Already uses the glossary word: 'ravni vodilica' is the nominative plural of 'ravan'.
- `site/content` 06c0aab253d86d67: Already uses the glossary word: 'bez ravni' is the genitive singular of 'ravan', used twice.
- `site/content` 6b6dd74a2ee3b31b: Already uses the glossary word: 's dijela' is the genitive singular of 'dio'. Not a term issue: 'koji nije trebao biti uklonjen' spells out what the English only implies.
- `site/content` fd9cbd2208581373: part: "dijelu" is the dative singular of the glossary word "dio"; the checker missed the inflection.
- `site/content` 96851b95f1cc5800: plane: "ravni" is the genitive singular of the glossary word "ravan"; the checker missed the inflection.
- `site/content` 3a4d9428108fd44c: part: "dijela" is the genitive singular of the glossary word "dio"; the checker missed the inflection.
- `site/content` c0dfc4d273410842: plane: "ravni" is the genitive singular of the glossary word "ravan", missed by the checker. part: "any part of the stock" means a portion of the stock, not a workpiece; "dijela" says that correctly. (other sense: part)
- `site/content` 2e56509d1f955622: axis: "ose" is the genitive singular of the glossary word "osa"; the checker missed the inflection.
- `site/content` 1ee5a7fcd8a4e861: "dijela" (twice) is the genitive singular of the glossary word "dio"; the checker missed the inflection.
- `site/content` 9c9a20070cce2e17: "vanjsku stranu dijela" uses "dijela", the genitive singular of the glossary word "dio"; the checker missed the inflection.
- `site/content` 0c017001543c67d9: "STL dijela" uses "dijela", the genitive singular of the glossary word "dio"; the checker missed the inflection.
- `site/content` 358a8ac2b6ebecf2: "razmjeru vašeg dijela" uses "dijela", the genitive singular of the glossary word "dio"; the checker missed the inflection.
- `site/content` a5e3f24e35d80a3b: The glossary words are already there in inflected form: "dijela" is the genitive of "dio" (part) and "osu" is the accusative of "osa" (axis); the checker missed both.
- `site/content` 4761a791a45ae56a: "poravnanje dijela" already uses the glossary word: "dijela" is the genitive of "dio".
- `site/content` 5b018240e360648e: "okretanje dijela" already uses "dio" (genitive "dijela"); "square to the setup" means aligned with the setup's axes, not tilted, and "okomito" would read as perpendicular to the setup. (other sense: square)
- `site/content` f6ec5c8b6d1d9737: "obrtne ose" already uses the glossary word: "ose" is the genitive of "osa".
- `site/content` 54a8e5854f640dec: "u ravni G18 (ZX)" already uses the glossary word: "ravni" is the locative of "ravan".
- `site/content` 013bf1aa3e52071d: The text already uses the glossary word: 'dijela' (uglove dijela, ugao dijela) is the genitive of 'dio', which the checker missed.
- `site/content` 31fa774f61608f69: 'tilt' here is the inclination of the work offset (WCS) off Z, not the tilting of a rotary axis or the tool; 'zakretanje' would read as swivelling and blur with the Turn buttons, so 'nagnuta' / 'polja za naginjanje' stands. (other sense: tilt)
- `site/content` a7ad96ad8459bb32: The translation already uses the glossary word: "ispod dijela" is the genitive singular of "dio" (part), an inflection the checker missed.
- `site/content` e43a951767aa378c: "brzog hoda" is the genitive of the glossary word "brzi hod"; the checker missed the inflection.
- `site/content` bf3e9511b3cfe5cb: "brzog hoda" is the genitive of the glossary word "brzi hod"; the checker missed the inflection.
- `site/content` 942a8c0af54ba201: "part number" is the catalogue number of the tool, not a machined part; "kataloški broj dijela" says this and already has "dijela", the genitive of "dio". (other sense: part)
- `site/content` ea0cd2ec20d501cf: Already uses the glossary word: "broj dijela" and "broju dijela" have "dijela", the genitive of "dio"; the checker missed the inflection.
- `site/content` 0f9aeae3aab19404: Already uses the glossary word: "odabir vrha ili ose" has "ose", the genitive of "osa"; the checker missed the inflection.
- `site/content` b88ddbaec3b11ced: "cutting part" is the cutting portion of the tool, not a workpiece; "reznim dijelom" is correct and is also an inflection of "dio" that the checker missed. (other sense: part)
- `site/content` 063b7502208ffed3: Already has "stezi", the dative of "stega", which the checker missed; but the clamp here is the holder's grip on the tool shank, not a device that presses the work down, so a native reader should confirm "stega" for this sense. (other sense: clamp)
- `site/content` edc6084822f90412: axis: the text already uses the glossary word; "na osi" is the locative singular of "osa".
- `site/content` 74d21f18a79d6de4: part: here a component of a tool stack, not a finished workpiece; the text already says "dijelovi", the nominative plural of "dio", which is right for this sense. (other sense: part)
- `site/content` 9614796f3ebdbd8a: part: here a component of a tool in the library, not a finished workpiece; the text already says "dijelove" and "dijelu", inflections of "dio", which are right for this sense. (other sense: part)
- `site/content` 090f2e6b6c565f4c: part: here the tool component being edited, not a finished workpiece; the text already says "dijela", the genitive singular of "dio", which is right for this sense. (other sense: part)
- `site/content` cb56936ecb42a1f2: axis: the text already uses the glossary word; "duž ose čahure" has the genitive singular of "osa".
- `site/content` 44e732d11c331458: axis: the text already uses the glossary word 'osa' in the accusative singular ('Z osu i X osu'); the checker missed the inflection.
- `site/content` 26dc4a4c813ff4c1: "clamp" is a verb here (the vise jaws clamp across Y or X), correctly given as "stežu"; the glossary word "stega" is the noun for a separate clamping device, which this text does not mention. (other sense: clamp)
- `site/content` ba804eca63f168f2: "osi" and "ose" are correct inflections (locative and genitive singular) of the glossary word "osa"; the checker missed them.
- `site/content` ddd1a197cbbc5645: "dijelom" ("zajedno s dijelom") is the correct instrumental singular of the glossary word "dio"; the checker missed it.
- `site/content` e0426eca978ecd5b: "dijela" ("unutar dijela") is the correct genitive singular of the glossary word "dio"; the checker missed it.
- `site/content` e9541d32a1b25af4: the text already has the glossary word: "C osom" and "Y osom" are the instrumental of "osa" (axis); the checker missed the inflection.

## Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 537 uses, 455 ok, 64 other sense, 18 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 7968 uses, 7090 ok, 539 other sense, 339 violations.
- The glossary of these counts is a copy of `data/glossary` with `pilot/docs-i18n/bs-wordlist.tsv` as its `bs.tsv`, as in the first run.
- The word list is in `pilot/docs-i18n`, because the site build allows no other file in the folder of a language.

## Time and tokens (without read 3 and read 4)

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 103 | 446 | 3553634 | 3976248 | 1102478 | 25.64 | 101 |
| glossary | 97 | 388 | 702513 | 1428247 | 66913 | 7.25 | 11 |
| read1 | 103 | 412 | 2481178 | 3146198 | 159434 | 23.67 | 24 |
| read2 | 103 | 414 | 2428027 | 3146549 | 131625 | 22.69 | 20 |
| retry | 19 | 78 | 170175 | 335140 | 16399 | 0.88 | 3 |
| wordlist | 8 | 192 | 1486895 | 7996973 | 185608 | 19.88 | 33 |

Wall time: 2026-12-23 19:14 PST to 2026-12-23 22:58 PST. List price is what the tokens would cost on the API; the run used a subscription.

## Second run (2026-12-28)

CamCraft's pages changed between `7610d3063e` and `bd18d80c22`, the commit of the release v0.34.0. The run translated the 150 segments that were
new or changed (148 of `site/content`, 2 of `docs/user-guide`). Every other paragraph is as it was.

1. Draft by Claude Sonnet, with the rules of the language and the old translation of each paragraph.
2. Check of the meaning, numbers, code and links, then of the glossary and the terms that stay in English: all segments beside the English, by
   another model (Claude Opus).
3. One more full meaning read of the 26 paragraphs that warn, or say what a check does not prove, by a third fresh reader (Claude Opus).
4. Final pass by the agent of the run: the paragraphs that were wrong in several languages, compared across all languages, and searches for
   mechanical slips. It was not another full read.

A: a reader could do something wrong or unsafe. B: another meaning. G: glossary, or a term that stays in English. L: language. All were corrected.

| Step | A / B / G / L |
|---|---|
| 2, all 150 segments | 1 / 6 / 6 / 5 |
| 3, 26 safety paragraphs | 0 / 0 / 0 / 0 |
| 4, final pass | 0 / 0 / 0 / 0 |

Class A:

- `afe5d654`: vise and clamp were both stega, so "a clamp is not judged" also covered vises; held post read as kept.

Class B:

- `0260eb3d`: "path extension" was translated as toolpath; it is the file path.
- `54bd2f2c`: Z stop, upper stop and slide stop used graničnik (also a workholding stop); now end of Z travel.
- `1791ce79`: "tooltip" read as "description of the (cutting) tool".
- `35b0292c`: "tooltip" read as "description of the (cutting) tool".
- `d9b8b6ed`: "beside the program" said NC program; it is the CamCraft program.
- `438c8717`: pass lead was only the lead-in; it is lead-in or lead-out.

### Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 552 uses, 408 ok, 63 other sense, 81 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 7006 uses, 5483 ok, 748 other sense, 775 violations.
- Violations in the segments of this run: 12 ("part" 8, "axis" 4). Left after the reads, mostly
  an inflected or a fitting word that the check does not know. The others are in segments that this run did not change.

This is not a native review. Tokens and time were not recorded.

## Third run (2026-12-30)

CamCraft's pages changed between `bd18d80c22` (the commit of the release v0.34.0) and `d4955b89a2`. The run refreshed `docs/user-guide` only: the wire EDM page (`agie-wire-edm.md`) has one new paragraph (the round corners of a STEP solid are written as arcs) and one changed one (an opening of straight walls must be convex, and the facets of a mesh pass when they are long enough). `plan` gave the 2 segments of this page; every other paragraph is as it was. The pages are built from `d4955b89a2`, and the count after the run shows 0 pages behind for this language.

1. Draft by qwen4 (labs-q1610-qwen4), with the rules of the language and the old translation of each paragraph.
2. The tool's checks: `apply` (tokens, numbers, code, links, glossary), then `build` and `check`: 0 page errors, 0 segments missing.
3. Meaning read by the agent of the run, each translation beside the English. No correction came out of it.
4. No glossary flag in the segments of this run, and no new word decision, so `rules.d/bs.md` is unchanged.

This is not a native review. Tokens and time were not recorded.

## Meaning read of the wire EDM update (2027-01-01)

Checked `docs/user-guide/agie-wire-edm.md` against CamCraft `main` (`485ba2026f`, 2027-01-02): no upstream text change since `d4955b89a2`. Both changed paragraphs of the 2026-12-30 run (`6c595ab1` and `809aaedb`) were read beside the English for numbers, units, limits, glossary terms, kept English names and `rules.d/bs.md`, and the user-guide pages were rebuilt from `485ba2026f`.

Corrections applied through `plan`, `apply`, `build` and `check` (left `reviewed: no`):

- 6c595ab1: "stjenke" -> "stijenke" (matching the rest of the page) and "blokove `G03`" word order.
- 809aaedb: "stjenki"/"stjenke" -> "stijenki"/"stijenke" (matching the rest of the page).

Check of `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 556 uses, 410 ok, 65 declared another sense, 81 violations.

This is not a native review. Tokens and time were not recorded.
