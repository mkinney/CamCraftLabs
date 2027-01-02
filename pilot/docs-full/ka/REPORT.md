<!-- provenance: report of the full docs translation run (xlate-ka-job); made by the driver, our own text. -->
# CamCraft docs in Georgian: full run report

**Machine translation, not natively reviewed.** Made by Claude agents; a native reader comes after.

- Source: NeoTech/Camcraft `7610d3063e`, `docs/user-guide` and `site/content`.
- Memory: `pilot/docs-full/memory/ka` (no pilot memory: it started empty).
- Pages: `pilot/docs-full/ka/user-guide` and `pilot/docs-full/ka/site` (`build --target labs`).
- **The shop terms are less certain** than in the other languages: the glossary was thin, so a word list came first (`pilot/docs-i18n/ka-wordlist.tsv`: word, source, confidence). Each page says so in its notice.

## Steps

1. Draft: one Claude Sonnet agent per job of about 1,500 words, with the translator rules, the glossary rows of the job, the errors that came back in earlier languages, and the English page text around the segments.
2. Refused answers went back to Sonnet once with the reason; what was still refused went to Claude Opus. What Opus could not fix stays open (counted below).
3. Full meaning read: a fresh Claude Opus reader per job read each segment beside the English for changed meaning only, and wrote corrections (class A: safety or instruction; B: other). They went through the tool's checks.
4. Pages with a warning word in English got a second read by another fresh Opus reader that saw only the final text and the English; its findings were applied the same way and are counted apart.
5. `build` and `check`. For each glossary violation that `check` reported, a fresh Opus agent either put in a glossary word that fits, or kept the text with a reason (another sense declared, or an inflection that the check does not see). Then `build` and `check` again.

The run made no third meaning read; it came later, see "Read 3". Rule of the run: when read 2 makes more than 1 class A correction in 100 warning segments, the pages with a warning word get a third read by another fresh Opus reader. Read 2: 7 class A in 5157 warning segments (0.14 in 100).

## Numbers

| Part | Segments planned | Accepted | Still refused (open) | Read 1: A / B (applied) | Read 2: A / B (applied) | Read 3: A / B (applied) | Glossary flags: fixed / kept |
|---|---:|---:|---:|---|---|---|---|
| docs/user-guide | 530 | 530 | 0 | 6 / 6 (12) | 0 / 2 (2) | see "Read 3" | 0 / 32 |
| site/content | 4770 | 4741 | 29 | 23 / 88 (111) | 7 / 37 (44) | see "Read 3" | 6 / 362 |

## Read 3

A third meaning read (2026-12-26) by fresh Claude Opus readers that had no part in the earlier steps: 6 subagents of the agent that ran
the read, in 24 parts.

- **What was read:** a script listed each segment whose English has a warning, a prohibition, an order of steps, an axis, a direction, a
  side, a sign, a unit or a limit. That is 3990 of the 5271 segments with words. A reader had the English beside each one and had to
  name its critical words; a script checked that no segment was left out (2 of 8878 of the named words are not in the text as written).
- **Search:** each fault that came back was searched for in all segments, also those that were not listed.
- **Last read:** other fresh readers read the segments that this work had changed most (182), beside the English.

| | A | B | Applied |
|---|---:|---:|---:|
| Read 3, named by the readers | 1 | 25 | 26 |
| Same faults in other segments, found by the search | 14 | 137 | 151 |
| Last read | 0 | 4 | 4 |

Class A: a person could do something wrong at the machine by it. Class B: other. Two small steps came after the search and are not in the
table: the clamp clearance of a sheet job (3 segments) and headings of `agie-wire-edm.md` (3); and 39 segments after the last read, a tool holder that was still a clamp and cells with height fields (Clearance Z, Top Z, Bottom Z), whose names now
stand in English as in the app. All corrections went through `plan` and `apply`; none was refused.

- **A, capture of a punch:** "confirm the capture for each punch" was *აღბეჭდვა*, an imprint or a recorded image. Now *დაჭერა*, held.
- **A, clearance as a level** (14, all of the search): the clearance height, plane or radius was *ღრეჩო*, a gap. Now *უსაფრთხო სიმაღლე*,
  *უსაფრთხო სიბრტყე*, *უსაფრთხო რადიუსი*. *ღრეჩო* stays where the English means a gap.
- **B:** names of the app in Georgian only; a fixture word or a clamp for the tool holder; a lathe tool for a milling cutter; the origin of
  the stock for the work origin.

The word decisions are in `tools/docs-i18n/rules.d/ka.md`, and `scripts/site/test_docs_reports.py` has the clearance rule as a test.

**Limits.** The readers were not tested with planted faults. The 1281 segments that the script did not list were searched for the
returning faults, not read. The clearance words were corrected in a step of their own. This is not a native review.

**Open.** For a native reader: *ტორსული ფრეზი* or *თითა ფრეზი* for an end mill, *ფრეზი* or *ფრეზა*, and the labels of settings in tables that stand in Georgian only.

## Glossary flags kept, with the reason

- `docs/user-guide` a45a6149cc010c47: "Cut" stands only in the product name Berco Cut, which stays as it is; "cutting steps" already uses the genitive ჭრის of ჭრა. (other sense: cut)
- `docs/user-guide` e56744d6c29ea158: "Verify" here means check the setup on the control, not the cut result against the model, and შეამოწმეთ is already the imperative of შემოწმება; "work datum" is the work zero (სამუშაო ნულოვანი წერტილი), and ბაზა would wrongly mean a reference feature on the part. (other sense: verify, datum)
- `docs/user-guide` 3573202677212b23: "Vertical walls" is already ვერტიკალური კედლები, the regular plural of კედელი (the stem drops its ე), which the checker missed.
- `docs/user-guide` 0a6aaadf6b265acc: "Vertical walls" is already ვერტიკალური კედლებით, the instrumental plural of კედელი (the stem drops its ე), which the checker missed.
- `docs/user-guide` 80bbe0b8de544f71: "Cut" is a verb here for the plot running the passes in order (შესრულდა), not the noun for one cut; "cutting move" already uses the genitive ჭრის of ჭრა. (other sense: cut)
- `docs/user-guide` dcbbaafbdc2fd7e4: plate: the text already has ფილის, the genitive of the glossary word ფილა
- `docs/user-guide` 046a547cdd5bca1f: cut: the text already has ჭრებს, the dative plural of the glossary word ჭრა
- `docs/user-guide` dd74d35f1867fe1e: cut: the text already has ჭრის, the genitive of ჭრა; wall: it already has კედლის, the genitive of კედელი with the regular vowel loss
- `docs/user-guide` 02431646c8990f66: cut: the text already has ჭრის, the genitive of the glossary word ჭრა
- `docs/user-guide` 20ecf5527eb643b6: 'cut' is already translated with the glossary word: ჭრისგან is ჭრა in the genitive with -გან (away from the cut); the checker missed the inflection.
- `docs/user-guide` 828e1932ff25ac4c: 'plate' is already translated with the glossary word: ფილის is the genitive of ფილა; the checker missed the inflection.
- `docs/user-guide` cc6d3d1f6dc0d456: 'wall' is already translated with the glossary word: კედლები is the regular plural of კედელი, with the stem vowel dropped; the checker missed the inflection.
- `docs/user-guide` cab65056f564a26a: 'verify' is already translated with the glossary word: გადაამოწმეთ is the imperative of გადამოწმება (and შეამოწმეთ, for 'check', of შემოწმება); the checker missed the verb form.
- `docs/user-guide` 51cacb1080e91381: Both terms are already there in inflected form: 'გადაამოწმეთ' is the imperative of გადამოწმება (verify), and 'ჭრის' in 'გამომყოფი მონაკვეთის ჭრის წინ' is the genitive of ჭრა (cut).
- `docs/user-guide` 334b29570a1aead2: 'Wire' occurs only in the operation name Wire Contour, which stays in English; the segment does not mention the wire itself. (other sense: wire)
- `docs/user-guide` c3bcd29299abfa52: 'After the cut' is already 'ჭრის შემდეგ', the genitive of ჭრა; 'cut the wire' is the verb for severing the wire, correctly 'გადაჭერით'.
- `docs/user-guide` 22e7eae5993d17e6: 'Cut' is only a verb form here ('pass cut before it', 'is cut from Top Z down'), not the noun; the text correctly uses 'შესრულებულ' and the verb 'იჭრება'. (other sense: cut)
- `docs/user-guide` 1d71fdafd150c0c9: The noun in 'in one cut' is already 'ერთი ჭრით', the instrumental of ჭრა; the other uses are verbs, translated 'იჭრება' and 'ჭრის'.
- `docs/user-guide` a06de4d1b9f053d8: 'Cuts' is only a verb here ('The last band cuts its strip'), not the noun; the text correctly uses the verb 'ჭრის'. (other sense: cut)
- `docs/user-guide` ea95bc3366c1cd12: slot: the text already uses the glossary word ღარი, inflected as ღარს (dative) and ღარზე (on the slot); the checker missed the inflection.
- `docs/user-guide` f99626a561f26920: cut: the text already uses the glossary word ჭრა, inflected as ჭრებს (dative plural); the checker missed the inflection.
- `docs/user-guide` ff47272f42c098c4: verify: the text already uses შეამოწმე, the imperative of the glossary verbal noun შემოწმება, which the English imperative needs; the checker missed the inflection.
- `docs/user-guide` fbd5ef4180f00a78: dimension: the text already uses the glossary word ზომა, inflected as ზომები (plural); the checker missed the inflection.
- `docs/user-guide` a2b31a736f72dc2b: slot: the text already uses the glossary word ღარი, inflected as ღარების (genitive plural); the checker missed the inflection.
- `docs/user-guide` 6ceb46b9a8ba48f5: Already uses the glossary word: "ზომები" is the nominative plural of "ზომა" (the final -ა drops before -ები); the checker missed the inflection.
- `docs/user-guide` 5c62b5386dc20d6c: Already uses the glossary word: "ხედში" is "ხედი" with the postposition -ში (in the view); the checker missed the inflection.
- `docs/user-guide` 0037311facc2c445: Already uses the glossary word: "ხედში" is "ხედი" with the postposition -ში (in the view); the checker missed the inflection.
- `docs/user-guide` 8dc38fab5e6fa73a: Already uses the glossary word: "ხედზე" is "ხედი" with the postposition -ზე (over the view); the checker missed the inflection.
- `docs/user-guide` 61a435650e322cdf: "ხედში" is the glossary word ხედი in the locative (3D view); the checker missed the inflection.
- `docs/user-guide` 0d00903fff2f31bf: "ზომის ხაზები" has the glossary word ზომა in the genitive (dimension lines); the checker missed the inflection.
- `docs/user-guide` 8cbfda86efc476c4: "ფილის საერთო სიგრძე" has the glossary word ფილა in the genitive (length of a plate); the checker missed the inflection.
- `docs/user-guide` 8dd7a1c2813b92ca: "ფილის" and "ფილები" are the glossary word ფილა in the genitive and plural (fixture plate); the checker missed the inflections.
- `site/content` 8c0e07eae2c22661: "ზომები" is the regular nominative plural of the glossary word "ზომა" (the final -ა drops before -ებ-); the checker missed the inflection.
- `site/content` 03dc75ef96c37646: "sheet" is already translated with the glossary word: "ფურცლის" is the regular genitive of "ფურცელი" (the stem vowel drops), which the checker missed.
- `site/content` c2c8f0ebf34e30a2: The English 'cut' is a verb here, and the text already has the matching verb form 'ჭრის' of the glossary word 'ჭრა' ('ბურღი ჭრის ... კონუსით'); the checker missed the inflection.
- `site/content` 91c6df1ebf914a10: The text already uses the genitive 'ჭრის' of the glossary word 'ჭრა' ('შესრულებული ჭრის მოძრაობები' for 'the moves cut'); the checker missed the inflection.
- `site/content` b91edfa442c415c4: Already uses the glossary word: "ზომების" is the genitive plural of "ზომა" (the final ა drops before -ებ-), which the checker missed.
- `site/content` db06a443fae43de9: "work datum" here is the work zero (coordinate origin), correctly given as სამუშაო კოორდინატთა სათავე; ბაზა means a reference feature on the part, the wrong sense (known error). (other sense: datum)
- `site/content` 61ff7a5d417af68c: The translation already uses the glossary word: ზომები is the regular plural of ზომა (the final ა drops), which the checker missed.
- `site/content` 37987df46495070e: 'each cut height' is already 'ჭრის თითოეულ სიმაღლეზე'; 'ჭრის' is the genitive of the glossary word 'ჭრა', which the checker missed.
- `site/content` 96a3ea15735d816b: 'sheets' and 'per-sheet' are already 'ფურცლებზე' and 'ფურცლისთვის', inflections of the glossary word 'ფურცელი' (the stem vowel drops), which the checker missed.
- `site/content` 09bb87512244105e: 'the sheet job' is already 'ფურცლის სამუშაოს'; 'ფურცლის' is the genitive of the glossary word 'ფურცელი' (the stem vowel drops), which the checker missed.
- `site/content` 15c4a1fabf3497d7: The text already uses the glossary word: ფურცლის (twice) is the regular genitive of ფურცელი, with the stem vowel dropped, in the sheet stock sense.
- `site/content` df2998311c1c52c9: The text already uses the glossary word: ფურცლოვანი მასალა (sheet goods) is the regular adjective from ფურცელი, with the stem vowel dropped.
- `site/content` 432fd8fdc3779530: Drill and Drilling are the names of an app operation and a ribbon group here, so they stay in English; the hole itself is ნახვრეტი. (other sense: drill)
- `site/content` 205845ad39e6503e: Drill is the name of the app operation that is refused here, so it stays in English. (other sense: drill)
- `site/content` 27a854cb8f7fbf4d: The text already uses the glossary word: ჭრის წინ (before cutting) has the regular genitive of ჭრა.
- `site/content` ba7e7df2c5feb5e0: "cut faster" is already translated with "ჭრიდეს", a finite verb form of the glossary word ჭრა that the checker missed.
- `site/content` edbd2b01c6add0bf: "saw cut" is already "ხერხის ჭრიდან", the ablative of the glossary word ჭრა; "you cut" is "მოჭრილი", a participle of the same root.
- `site/content` b393bea8b2981a39: "Thin walls" is already "თხელი კედლები", the regular plural of the glossary word კედელი (the stem vowel drops), which the checker missed.
- `site/content` d44b3158f41eadb8: "rather than cut" is already "ჭრის ნაცვლად", with the genitive of the glossary word ჭრა, which the checker missed.
- `site/content` 69b57a146f0269d5: Already uses the glossary word: "ჭრის" is the genitive of "ჭრა" ("after the cut"); the checker missed the inflection.
- `site/content` fd3f094c308ecdac: Already uses the glossary word: "ჰაერში ჭრის" (air cut) has the genitive of "ჭრა"; the checker missed the inflection.
- `site/content` fe94cb688c26dfc8: Already uses the glossary word: "მხარდაჭერილი ჭრების" (supported cuts) has the genitive plural of "ჭრა"; the checker missed the inflection.
- `site/content` 89e1d183bd5d37d1: "standalone post tool" is a software program, not a cutting tool; the text says პროგრამა (program), and ინსტრუმენტი/იარაღი next to a traverse move could be read as a cutting tool (known error for "post tool"). (other sense: tool)
- `site/content` 43a799ea3acadad1: "cuts the indexed linear moves" is already translated with "ჭრის", the finite verb form of the glossary word "ჭრა"; the checker missed the inflection.
- `site/content` 16fc06910268226e: "section" here is a program section of the posted NC code (probe section, section with tool centre point control), not a cut through a part on a drawing; კვეთი/ჭრილი would be wrong, სექცია is right. (other sense: section)
- `site/content` ddbe3116657b9a0b: datum here is the work zero that control cycle 247 sets, not a reference feature on the part; ბაზა would give the wrong sense, and კოორდინატთა ნულოვანი წერტილი is right. (other sense: datum)
- `site/content` 4c2fadb533901aa2: The text already uses გადაამოწმეთ, the imperative of the glossary word გადამოწმება; the checker missed the inflection.
- `site/content` 2ffe1b267f7fc371: verify is already შეამოწმეთ, the imperative of the glossary word შემოწმება; 'three-axis operation' means the machine running in three axes, not a machining step, so მუშაობა is right and ოპერაცია would be wrong. (other sense: operation)
- `site/content` 98032782bc1960e0: The text already uses ჭრიდან, the ablative of the glossary word ჭრა; the checker missed the inflection.
- `site/content` db748af1d1c0a5d8: The text already uses ჭრის (genitive of ჭრა, in ჭრის ზონიდან) and ღარში / ღარებში (inflections of ღარი); the checker missed them.
- `site/content` 25e6fa8bb4128102: The text already uses ღარები and ღარში, inflections of the glossary word ღარი; the checker missed them.
- `site/content` 829ffc0790facf11: "deep cuts" is already "ღრმა ჭრისთვის", the regular inflection of the glossary word ჭრა (final ა drops); the checker missed it.
- `site/content` dfd02a7d435df612: "slots" is already "ღარებში", the plural locative of the glossary word ღარი; the checker missed it.
- `site/content` 8c64f90aac6d0191: "cut" is already "ჭრიდან" and "ჭრისას", regular inflections of the glossary word ჭრა; the checker missed them.
- `site/content` 8c5827d8e5ce7e72: "cut" and "cuts" are already "ჭრის" and "ჭრებისთვის", regular inflections of the glossary word ჭრა; the checker missed them.
- `site/content` 02a604544e09bcc3: "The first cut" is already "პირველი ჭრისას", a regular inflection of the glossary word ჭრა; the checker missed it.
- `site/content` d3c6b09c59159f0f: ჭრებისთვის is the plural of the glossary word ჭრა ("for the first cuts"); the checker missed the inflection.
- `site/content` 276a78b7d19f7a32: ჭრის and ჭრიდა are finite verb forms of the glossary word ჭრა, right for the English verb "cut"; the checker missed them.
- `site/content` 1ef3125946c68e61: მოჭრილი is the participle of the glossary word's verb, right for "a cut floor"; the checker missed it.
- `site/content` bbf2476487c729b7: კედლები is the regular plural of კედელი (the stem vowel drops), and ჭრის is the verb form of ჭრა; the checker missed both.
- `site/content` 5e6c058a018fe018: იჭრება ("gets cut") is the passive verb form of the glossary word ჭრა; the checker missed it.
- `site/content` 340b5676c49cf61c: "is cut" is a verb here; the text has the finite verb იჭრება, of the same root as ჭრა. (other sense: cut)
- `site/content` 7c56774cc5a77578: The text already uses ჭრა: ჭრისთვის ("for a cut") and ჭრის ("first-cut check") are its correct inflections.
- `site/content` 70cd58ef387d6b3c: "cuts the ridge to a quarter" means reduces it, not a cutting action; ამცირებს is right. (other sense: cut)
- `site/content` be0260b4f1719c51: "cut it" is a verb (remove the layer), not the noun; მოხსენით is the natural verb for removing a layer. (other sense: cut)
- `site/content` cc942d8b7b79fb31: The text already uses ბაზა: ბაზიდან ("from a datum") is its correct inflection.
- `site/content` 79219c0b5625672a: The text already uses ღარი: ღრმა ღარებს ("deep slots") is its correct dative plural.
- `site/content` f9c3af57dd5c604c: The text already uses კედელი: კედლის is its correct genitive, with the regular vowel loss.
- `site/content` 8a78a5233b103c20: "cuts to centre" is a verb here; the text has the finite verb ჭრის, of the same root as ჭრა. (other sense: cut)
- `site/content` 7563b94f2c75ed14: "cuts deeper" is a verb here; the text has the finite verb ჭრის, of the same root as ჭრა. (other sense: cut)
- `site/content` 13980a04157a9451: The text already uses ჭრა: ღერძული ჭრისა ("axial cut") is its correct genitive.
- `site/content` 158334c20d548829: The text already uses კედელი: ციცაბო კედლებს ("steep walls") is its correct dative plural.
- `site/content` 2dde9b35252e2c96: cut: the text already has "ჭრის", the present-tense verb form of the glossary word ჭრა; the checker missed the inflection.
- `site/content` 6e3f1fbb2d02eafb: sheet: "ფურცლოვანი მასალის" is the regular adjective of ფურცელი (the stem loses its vowel); cut: "ჭრის" is an inflection of ჭრა. The checker missed both.
- `site/content` 2589455e59dd10fd: cut: "ჭრით" is the instrumental case of the glossary word ჭრა; the checker missed the inflection.
- `site/content` 3b377fa009d2ea92: cut: "ჭრის დროს" (during the cut) has the genitive case of the glossary word ჭრა; the checker missed the inflection.
- `site/content` b8f2c2bd656b2808: cut: the text already has "ჭრის", the present-tense verb form of the glossary word ჭრა; the checker missed the inflection.
- `site/content` 55c37f14f3f08104: slot: "ღარმა" is the ergative case of the glossary word ღარი; the checker missed the inflection.
- `site/content` fc8f0dfb3572334e: slot: "ღარს" is the dative case of the glossary word ღარი; the checker missed the inflection.
- `site/content` c30b537f2f585d18: Already uses the glossary word: ღარები is the nominative plural of ღარი (slot); the checker missed the inflection.
- `site/content` b20a03cb6e885d0c: Already uses the glossary word: ჭრები is the nominative plural of ჭრა (cut); the checker missed the inflection.
- `site/content` 2d5e49b5e9f435dd: Already uses the glossary word: ჭრის (in ჭრის დროს, 'while it cuts') is the genitive of ჭრა (cut); the checker missed the inflection.
- `site/content` 795b63ab45293cd3: "ყოველი ჭრის წინ" already uses the glossary word: ჭრის is the regular genitive of ჭრა (before each cut); the checker missed the inflection.
- `site/content` c56444039d0aa13f: "cuts" is a verb here (the operation cuts rings), not the noun of the glossary; the finite verb ჭრის of the same root is correct. (other sense: cut)
- `site/content` b9215ba549e3dfb6: "ღარების მასივს" already uses the glossary word: ღარების is the regular genitive plural of ღარი (slot pattern); the checker missed the inflection.
- `site/content` fd747726829d254c: The text already uses the glossary word: "ღარს" is the dative of "ღარი" (groove); the checker missed the inflection.
- `site/content` f113b9e4ec0fc6ed: "cuts" and "is cut" are verbs here, not the noun of the glossary; the text already has the matching verb forms "ჭრის" and "იჭრება" of "ჭრა". (other sense: cut)
- `site/content` 144614c44b7fddd7: 'ჭრით' is the instrumental of the glossary word ჭრა (in one cut); the checker missed the inflection.
- `site/content` 081fe60f250cdaa5: 'ფურცლოვანი მასალის' is the regular adjective of ფურცელი (stem ფურცლ-), correct for sheet goods; the checker missed the form.
- `site/content` 516d403e881176d7: 'ფურცლოვანი მასალის' is the regular adjective of ფურცელი (stem ფურცლ-), correct for sheet goods; the checker missed the form.
- `site/content` f658398576f69716: 'ფურცლოვან ნამზადზე' uses the regular adjective of ფურცელი (stem ფურცლ-), correct for sheet stock; the checker missed the form.
- `site/content` 4e277e03a8a976b1: 'ფურცლოვანი დეტალისთვის' uses the regular adjective of ფურცელი; 'cut' is a verb participle here (cut from a drawing), given as 'გამოსაჭრელი' from the same root as ჭრა. (other sense: cut)
- `site/content` f54ac4b24925749d: 'ზომების' is the genitive plural of the glossary word ზომა; the checker missed the inflection.
- `site/content` d2378b76ed4635b6: 'Cut' is an imperative verb here, not the noun; 'გამოჭერით' is the right verb from the same root as ჭრა. (other sense: cut)
- `site/content` 7898544935d52bd5: 'ფურცლოვანი ნამზადი' uses the regular adjective of ფურცელი (stem ფურცლ-), correct for sheet stock; the checker missed the form.
- `site/content` 5f4b8597b0ebb7a1: 'ფურცლოვანი ნამზადი' uses the regular adjective of ფურცელი (stem ფურცლ-), correct for sheet stock; the checker missed the form.
- `site/content` e27789487fefe1c6: 'ჭრის ადგილთან' has the genitive of the glossary word ჭრა; the checker missed the inflection.
- `site/content` 596c2903ef5b1a9e: 'cuts' is a verb and 'uncut' an adjective here, not the noun; 'ჭრის' (cuts) and 'გაუჭრელ' (uncut) are right and share the root of ჭრა. (other sense: cut)
- `site/content` d1198fa8f707b538: 'ჭრის თანამიმდევრობა' has the genitive of the glossary word ჭრა; the checker missed the inflection.
- `site/content` 796cc2e7715d4ab5: 'ფურცლის' is the genitive of the glossary word ფურცელი (the vowel drops); the checker missed the inflection.
- `site/content` b2d7df422b4585ca: The text already uses the glossary word: ფურცლის is the regular genitive of ფურცელი (the vowel drops), for the sheet of stock on the router.
- `site/content` cebc4914d03fcafc: The text already uses the glossary word: ჭრის is the regular genitive of ჭრა, in the explanation of the air cut as a trial pass in air without cutting.
- `site/content` b5d1dda758b0977c: Stock and Origin are names of commands in the Operations menu here, listed with Setups, Generate and Simulate; app labels stay in English. (other sense: stock, origin)
- `site/content` 9ff4eb8bcf933bc0: The text already uses the glossary word: ხედს is the dative of ხედი, here for the view area of the app.
- `site/content` 0714c0f7f6d08f02: The text already uses the glossary word: "ხედში" is the locative of "ხედი" (view); the checker missed the inflection.
- `site/content` 9338a482bfa99724: "ხედში" is already the locative of "ხედი" (view), missed by the checker; "Feed" is the on-screen name of a move type in the app's key, not the feed rate, so it stays in English. (other sense: feed)
- `site/content` 19c7ea17194c7234: wall is already translated with the glossary word: კედლები / კედლებს are the regular plural forms of კედელი (the stem vowel drops), which the checker missed.
- `site/content` d78639771de9d015: sheet is already translated with the glossary word: ფურცლოვანი (sheet-form, of stock) is the regular adjective from ფურცელი (the stem vowel drops), which the checker missed.
- `site/content` c7408f17a7f16bd2: "view" is already translated with the glossary word: "ხედში" is the inflected form (stem ხედ-, "in the view") of ხედი, which the checker missed.
- `site/content` 6c25037dc7b22a2c: "view" is already translated with the glossary word both times: "ხედში" (in the view) and "ხედს" (dative object) are inflected forms of ხედი, which the checker missed.
- `site/content` 66823e41fdd0b933: wall: the text already has "კედლის", the regular genitive of the glossary word "კედელი" (the stem vowel drops), which the checker missed.
- `site/content` 1e4918e5f46ff66e: view: here it is the 3D view of the app, not a projection on a drawing; the text has "ხედში", the dative of "ხედი", which is also the right word for the app view. (other sense: view)
- `site/content` f2b4bd1ed5050751: sheet: the text already has "ფურცლოვანი", the adjective formed from the glossary word "ფურცელი" (the stem vowel drops) and the normal word for sheet stock and sheet parts.
- `site/content` 0baff560f7179a10: order: here it is the order of tabs in the window, not the sequence of cuts; the text has "რიგს", the dative of "რიგი", which is right for tabs. (other sense: order)
- `site/content` 52c4ea4d75d518c1: Already uses the glossary word: "ჭრის" and "ჭრისთვის" are the regular genitive and benefactive of "ჭრა" (the final -ა drops), which the checker missed.
- `site/content` b5d1f5c5961abbfe: "view" is the 3D view of the app here, not a projection on a drawing; the text already says "ხედში", the regular locative of "ხედი", which is also the right word for the app view. (other sense: view)
- `site/content` c3036bf8778751ea: Already uses the glossary word: "ჭრის წინ" (before cutting) has the regular genitive of "ჭრა" (the final -ა drops), which the checker missed.
- `site/content` f4a7c5e24ce73c79: The text already uses the glossary word: "ჭრის" is the regular genitive of "ჭრა" (the final vowel drops), which the checker missed.
- `site/content` 3a69f72c29ea8b60: Already uses the glossary word: "ჭრის შედეგად მიღებული ნამზადი" (traced cut stock) has "ჭრის", the genitive of "ჭრა", which the checker missed.
- `site/content` b2e86c38ebb88c19: "while the tool cuts" is a verb, where the glossary means the noun; "ინსტრუმენტი ჭრის" is the correct finite verb of the same root as "ჭრა". (other sense: cut)
- `site/content` ac79cb5f37df53e4: "air cut" is already translated with the glossary word: "ჰაერში ჭრით" has "ჭრით", the instrumental case of "ჭრა", which the checker missed.
- `site/content` 2cf3eb8651d20a38: Already uses the glossary word: "ჭრის" is the inflected form of ჭრა, both as the verb (cuts the passes) and in "ჭრის სიღრმის"; the checker missed the inflection.
- `site/content` ff38692d4ff530d3: Already uses the glossary word: "ჭრის" is the present-tense form of ჭრა (Engrave and Trace cut flat planes); the checker missed the inflection.
- `site/content` 8c0ac12563a04138: Already uses the glossary word: "ჭრის სიბრტყე" (cut plane) has the genitive of ჭრა; the checker missed the inflection.
- `site/content` 3563a144edf01e0b: Already uses the glossary word: "ზომებს" is the dative plural of ზომა; the checker missed the inflection.
- `site/content` c193838398e7ec2c: Already uses the glossary word: "ჭრის სიღრმე" (cut depth) has the genitive of ჭრა; the checker missed the inflection.
- `site/content` b4a062bbf398fc17: "is cut as a circle" is a verb, while the glossary row is the noun; the text already has the matching verb form "იჭრება" of "ჭრა", which the checker missed. (other sense: cut)
- `site/content` dcfa88055519bf91: "part" here is a component of the machine in the `parts` tree, not a workpiece; "დეტალი" would be the wrong sense, and "ჩარხის კვანძი" (machine unit) is right. (other sense: part)
- `site/content` f8289a2e4920f479: "cut points" is "ჭრის წერტილებს": ჭრის is the genitive of the glossary word ჭრა, which the checker missed.
- `site/content` f89173813920858d: "never on a cut" is "არასოდეს ჭრისას": ჭრისას is an inflection of the glossary word ჭრა, which the checker missed.
- `site/content` 49e61d47723399d8: "is cut" is a verb here, the glossary means the noun; იჭრება is the correct passive verb of the same root as ჭრა. (other sense: cut)
- `site/content` 08c3e9acb9433899: "cuts nothing" is a verb here, the glossary means the noun; "არაფერს ჭრის" uses the correct verb of the same root as ჭრა. (other sense: cut)
- `site/content` b76171a456eaa2ba: "wall" is კედლის and "walls" is კედლებზე: regular inflections of the glossary word კედელი (the stem drops the vowel), which the checker missed.
- `site/content` 52c92c4055765852: "vertical walls" is "კედლები ვერტიკალურია": კედლები is the regular plural of the glossary word კედელი (the stem drops the vowel), which the checker missed.
- `site/content` bae105398be68ae5: "cuts to" is a verb here, the glossary means the noun; ჭრის is the correct verb of the same root as ჭრა. (other sense: cut)
- `site/content` 7d87df8b8dc4158f: Already uses the glossary word: "ხედში" is the inflected form (in the view) of "ხედი"; the checker missed the dropped final vowel.
- `site/content` 0edc1b4ca2289c7c: Already uses the glossary word: "ხედში" is the inflected form (in the view) of "ხედი"; the checker missed the dropped final vowel.
- `site/content` f37cc0eae9ee620e: "cuts" is a verb here (each span the level cuts), correctly translated with the verb "ჭრის"; the glossary row is the noun "ჭრა". (other sense: cut)
- `site/content` 182896ef30a082c9: 'never cut' is a verb here, not the noun of the glossary; the text has the finite verb იჭრება, from the same root as ჭრა. (other sense: cut)
- `site/content` c1756c39ece1e257: All flagged terms stand only inside quoted program messages, which stay in English; the prose around them has none of these terms.
- `site/content` 69f2a6299f5305d3: cut: already translated with the genitive ჭრის of ჭრა ('ჭრის გასწვრივ', 'ბოლო ჭრის გასწვრივ'), missed by the checker; part: 'no part of an entry' means a portion of the entry move, not a workpiece, so ნაწილი is right. (other sense: part)
- `site/content` 34579d176678f0af: wall: already translated with კედლებს and კედლებზე, regular plural forms of კედელი (the stem loses its vowel), missed by the checker; cut: a verb here ('does not cut'), translated with the finite verb ჭრის. (other sense: cut)
- `site/content` ea47b32b2c870cf6: 'the wrap cuts its seam' is a verb for the software opening the model along a seam, not a machining cut; the text has the finite verb ჭრის. (other sense: cut)
- `site/content` 30a9eac70e99ceb1: solid stands only inside a quoted program message, which stays in English; the prose around it does not have the term.
- `site/content` 202227ead0f330e2: 'is cut once' is a verb here, not the noun of the glossary; the text has the finite verb იჭრება, from the same root as ჭრა. (other sense: cut)
- `site/content` f18626c6f9acf9bf: "cut" is a participle here (miter-cut, cut at an angle: the shape of the cylinder end), not the noun for a cutting action; the text already has მოჭრილი, the participle of the same verb as ჭრა. (other sense: cut)
- `site/content` 3cabc4fbf22072bf: The text already uses the glossary word: ღარში is ღარი (groove) in the dative with -ში (in); the checker missed the inflection.
- `site/content` 52a29dd0ac8e3318: "is cut" is already rendered with ჭრით, the instrumental of the glossary word ჭრა; the checker missed the inflection.
- `site/content` a4f837a478ef024a: "the move is cut" is already rendered with ჭრით, the instrumental of ჭრა, and the verb "cut" with ჭრიან; the checker missed the inflection.
- `site/content` 2bb7187a1bdf740e: "earlier cuts" is already წინა ჭრები, the plural of the glossary word ჭრა; the checker missed the inflection.
- `site/content` 65716263cfed985c: "earlier cuts" is already წინა ჭრები, the plural of the glossary word ჭრა; the checker missed the inflection.
- `site/content` e0f286b947cd8bf4: "never cut in fewer" is a verb, correctly rendered with the verb იჭრება of the same root; the glossary word is the noun. (other sense: cut)
- `site/content` 0f859b1308eb6589: "cut only part of each turn": "cut" is a verb, rendered with ჭრის, and "part" means a portion (ნაწილი), not a workpiece. (other sense: cut, part)
- `site/content` 1b4d8c487a6f837c: Wall is already კედლის (genitive of კედელი) and groove is ღარში/ღარზე (cases of ღარი), which the checker missed; "cut with" is a verb form, rendered with იჭრებოდა. (other sense: cut)
- `site/content` f9d9a182d225805c: "The levels cut only the band" is a verb, correctly rendered with the verb ჭრის of the same root; the glossary word is the noun. (other sense: cut)
- `site/content` 151425eb940cbde3: "the ball also cuts sideways" is a verb, correctly rendered with the verb ჭრის of the same root; the glossary word is the noun. (other sense: cut)
- `site/content` e75477ffb53b3055: "the tool cuts" is a verb here; the text has ჭრის, the finite verb form of the glossary word ჭრა, which the checker missed. (other sense: cut)
- `site/content` 80396506b33abb27: "cuts climb" is a verb here; the text has ჭრის, the finite verb form of the glossary word ჭრა, which the checker missed. (other sense: cut)
- `site/content` cc140053f71804bd: "a datum face" is translated ბაზური წახნაგი; ბაზური is the correct adjective of the glossary word ბაზა, which the checker missed.
- `site/content` 369e3483e73cd4f5: "cuts" is a verb here, the glossary means the noun; the text has the finite verb of the same root (ჭრის). (other sense: cut)
- `site/content` c6882ffa0289f6d5: "nothing to cut" is a verb here, the glossary means the noun; the text has the same root (საჭრელს). (other sense: cut)
- `site/content` 277ca1ed83c88fc8: "no level has cut" is a verb here, the glossary means the noun; the text has the perfect verb of the same root (მოუჭრია). (other sense: cut)
- `site/content` aabcdda6ae53210c: All flagged terms stand only inside quoted program messages, which stay in English; "section" is also the Geometry section of the app, not a section cut. The other terms have their glossary sense but must not be translated there. (other sense: section)
- `site/content` 0b62cc762c88f4b7: The text already uses the glossary word: კედლებთან is the correct plural of კედელი (the stem loses its vowel), which the checker missed.
- `site/content` 3d09c1fcfcd16b40: cut: already there as ჭრის (genitive of ჭრა) in ჭრის ხერხი, 'how to cut it'; the checker missed the inflection.
- `site/content` 0c359ef074ba9030: datum: already there as ბაზების (genitive plural of ბაზა) in ბაზების არჩევას, 'datum picks'; the checker missed the inflection.
- `site/content` 7a30fdff3c98d06d: cut: already there as ჭრიდან (ablative) and ჭრებს (dative plural) of ჭრა; the checker missed the inflections.
- `site/content` b58c21d945994fa4: wall: already there as კედლები (plural of კედელი, the stem loses its vowel); the checker missed the inflection.
- `site/content` c7a9ff00ae0db82c: sheet: already there as ფურცლის (genitive of ფურცელი), here a thin sheet body of the model, not a drawing page; wall: already there as კედლის (genitive of კედელი); the checker missed both because the stems lose a vowel.
- `site/content` a445ded5e5617366: Already uses the glossary word: ჭრის is the regular genitive of ჭრა (the vowel drops), which the checker missed.
- `site/content` 859b12efadf51311: Already uses the glossary word: ჭრის მონაცემები (cut data) has ჭრის, the regular genitive of ჭრა, which the checker missed.
- `site/content` 0b9543c84f9f98c5: 'cut' is only a verb here and is translated with the verb of the same root (ჭრიან, ჭრის); 'operation' stands only inside the quoted program message, which stays in English. (other sense: cut, operation)
- `site/content` 9b112e2358d46e30: 'wall' is already there as კედლის, the genitive of კედელი (the vowel drops), which the checker missed; 'cuts' is a verb here, translated as ჭრის. (other sense: cut)
- `site/content` 1545a530931d1f3c: Both glossary words are already there in the genitive, which the checker missed: ჭრის (of ჭრა) in 'ბოლო ჭრის ზღვარს', and კედლის (of კედელი) in 'კედლის რადიალურ ნამეტს'.
- `site/content` f889a7577997e5cb: The glossary word is already there: ჭრის is the genitive of ჭრა in 'ჭრის რეცეპტები' (cut recipes), which the checker missed.
- `site/content` 9d81b41f816ec6ed: 'cuts' is a verb here (a new Face cuts down in steps), translated with the verb of the same root, ჭრის. (other sense: cut)
- `site/content` f5a138553060eacd: Already uses the glossary words: 'ჭრის' is the genitive of 'ჭრა' (top of its cut), and 'კედლის' is the genitive of 'კედელი' with the regular vowel loss.
- `site/content` 6ba8994850fe548f: Already uses the glossary word: 'ჭრის პირველი დონე' (first cut level) has the genitive of 'ჭრა'.
- `site/content` 9c96355d74b01915: Already uses the glossary word: 'კედლის' is the genitive of 'კედელი' with the regular vowel loss.
- `site/content` 48229dbff4bac008: Already uses the glossary word: 'კედლისთვის' (for the wall) is an inflection of 'კედელი' with the regular vowel loss.
- `site/content` 65648ca585cf5bbe: 'cuts' is a verb here, not the noun of the glossary; it is correctly translated with the finite verb 'ჭრის' (cuts). (other sense: cut)
- `site/content` c65bfb27ff80baa9: 'cuts at' and 'cuts to' are verbs here, not the noun of the glossary; they are correctly translated with the finite verb 'ჭრის' (cuts). (other sense: cut)
- `site/content` 9c0b61be518a7a86: Already uses the glossary word: 'კედლების' is the genitive plural of 'კედელი' with the regular vowel loss.
- `site/content` a7a226cffd7bb61a: "is cut" is a verb, correctly "იჭრება" (verb of ჭრა), where the glossary means the noun; "sheet part" is "ფურცლოვანი დეტალი", the adjective formed from the glossary word ფურცელი, which the checker missed. (other sense: cut)
- `site/content` 41fca171d8c727fe: "tool" occurs only in "tool containment", an app setting named inside the quoted program message, which stays in English. (other sense: tool)
- `site/content` ebaae1fef03f6bf4: "cuts" is a verb both times, correctly "იჭრება" and "ჭრის" (verb forms of ჭრა), where the glossary means the noun. (other sense: cut)
- `site/content` e49a9dd92fd95462: Both glossary words are already used in the genitive, which the checker missed: "კედლის" (კედელი) and "პირველი ჭრის" (ჭრა).
- `site/content` a5883648d8468020: The glossary word is already used, inflected, which the checker missed: "ვიწრო ღია ღარში" (ღარი, "in a narrow open slot").
- `site/content` d24beb001e6e72f1: "cut" is a verb here; the text already has the finite forms ჭრის and იჭრება of the glossary word ჭრა, which the checker missed.
- `site/content` 67aba2644ed838b6: "solid" is an adjective here (material is present below, no opening), not a closed volume body; მთლიანი მასალა says this, სხეული would be wrong. (other sense: solid)
- `site/content` 1e4ec04b17f0c9ef: "along the first cut" is already პირველი ჭრის გასწვრივ; ჭრის is the genitive of the glossary word ჭრა, which the checker missed.
- `site/content` c99fde650c9fa77b: "wall" is already კედლიდან, the regular form of the glossary word კედელი with the ending -იდან ("from") and the vowel dropped; the checker missed it.
- `site/content` 556480b0b82ae924: "verify" is already გადაამოწმეთ, the imperative of the glossary word გადამოწმება; the checker missed it.
- `site/content` b05da172a6276fad: slot is already translated with the glossary word: ღარს is the dative of ღარი.
- `site/content` e5da80d9e9f98937: dimension is already translated with the glossary word: ზომებს is the dative plural of ზომა.
- `site/content` 6a1e2882052e2b99: dimension is already there as ზომებს (dative plural of ზომა); tool occurs only in the app option name Entered tool, which stays in English. (other sense: tool)
- `site/content` 4141db0db4230a2e: Both glossary words are already there: ჭრის is the genitive of ჭრა, and ღარს is the dative of ღარი.
- `site/content` d7fb576ccdd97105: cut is only a verb here (is cut past, is cut), correctly translated with the verb იჭრება; the glossary word is the noun. (other sense: cut)
- `site/content` d04a94c7745146ca: Slot and Drill are names of operations here and stay in English. (other sense: slot, drill)
- `site/content` 934c64a7840ff6c4: cut is only a verb here (the tail is cut, the head is cut), correctly translated with the verb იჭრება; the glossary word is the noun. (other sense: cut)
- `site/content` 3ca0472ac96f3ab8: cut is already translated with the glossary word: ჭრის in ბოლო ჭრის დონემდე is the genitive of ჭრა.
- `site/content` 28291ef12c54f905: wall: კედლამდე and კედლიდან are correct inflections of კედელი (the stem loses its vowel); cut: a verb in the English, translated with იჭრება, the verb of ჭრა. (other sense: cut)
- `site/content` acde5e0476a46f08: cut: ჭრის in "ჭრის ზედა წერტილზე" is the genitive of the glossary word ჭრა.
- `site/content` f969380ca80a471d: cut: ჭრებსა is the plural dative of the glossary word ჭრა.
- `site/content` a47340126e21222b: slot: ღარები is the plural of the glossary word ღარი.
- `site/content` 6d4d58070b8a2efc: wall: კედლიდან and კედლებს are correct inflections of კედელი (the stem loses its vowel).
- `site/content` 377f5ce67aeff18a: wall: კედლის is the genitive of the glossary word კედელი.
- `site/content` 15069b5d1c6b05ec: wall: კედლის is the genitive of the glossary word კედელი.
- `site/content` d8d3a657bbb3a899: wall: კედლის is the genitive of the glossary word კედელი.
- `site/content` f1d4cef1b91cab83: cut: a verb in the English (is cut, cuts it), where the glossary means the noun; translated with იჭრება and ჭრის, the verb of ჭრა. (other sense: cut)
- `site/content` 5e4567248214eff7: cut: a verb in the English (the rings cut), where the glossary means the noun; translated with ჭრის, the verb of ჭრა. (other sense: cut)
- `site/content` d7e212cde0615013: cut: a verb in the English (cuts the part wall), where the glossary means the noun; translated with ჭრის, the verb of ჭრა. (other sense: cut)
- `site/content` 3f5f13e1c21c4c0e: cut: a verb in the English (cuts the same rings), where the glossary means the noun; translated with ჭრის, the verb of ჭრა. (other sense: cut)
- `site/content` b2688729327d177d: cut: ჭრის (cut depth) and ჭრისკენ (to the first cut) are correct inflections of the glossary word ჭრა.
- `site/content` 591e6811f41c6f24: The glossary word is there in the genitive: 'ჭრის სიღრმემდე' (cut depth) and 'ჭრის სიბრტყეში' (cut plane) are inflections of ჭრა.
- `site/content` b225c77d1050df3d: The glossary word is there in the genitive: 'ჭრის რეცეპტი' (cut recipe) is an inflection of ჭრა.
- `site/content` 373eb99b1531d075: The glossary word is there in the genitive: 'ჭრის შემოწმების შემდეგ' (once the cut is verified) is an inflection of ჭრა.
- `site/content` 2f833d718acf5482: The glossary word is there with a case ending: 'ყოველი ჭრისგან' (from every cut) is an inflection of ჭრა.
- `site/content` 5455083301c61d3e: All three glossary words are there inflected: 'ღარს' (ღარი), 'ჭრის სიგანე' and 'ჭრისას' (ჭრა), 'კედლების' (კედელი, with the regular vowel loss).
- `site/content` 283b1abbc53f8cc7: 'Face' is the name of the facing operation here, not a surface of a solid; წახნაగი would be the wrong sense, and the text keeps the name with a correct gloss (milling a flat surface). (other sense: face)
- `site/content` cd819a2d666578eb: The glossary word is there with a case ending: 'ვიწრო ღარზე' (on a narrow slot) is an inflection of ღარი.
- `site/content` a218a15ff2eaa3d6: slot and groove are already ღარს (dative of ღარი), wall is კედლებზე (plural of კედელი with regular vowel loss); 'cut with a ball end mill' is a verb, translated იჭრება, from the same root as ჭრა. (other sense: cut)
- `site/content` 655ed7ec17bf9cc2: wall is already კედლამდე ('up to the wall'), an inflection of კედელი with regular vowel loss.
- `site/content` 0954e768dd96158f: cut is only a verb here ('cut it as a plain Slot', 'cuts it'), translated with the verb forms მოჭერით and ჭრის, from the same root as ჭრა; the glossary means the noun. (other sense: cut)
- `site/content` 92e0fd29f01970f4: wall is already კედლის (genitive of კედელი with regular vowel loss).
- `site/content` 59f4c74d03f99873: wall is already კედლის (genitive of კედელი with regular vowel loss).
- `site/content` 5ba32f13db1fc554: grooves is already ღარები, the plural of the glossary word ღარი.
- `site/content` d869eda891d5bf28: 'is cut' is a verb here, the glossary row is the noun; the text has the finite verb of the same root, 'იჭრება' (twice). (other sense: cut)
- `site/content` f27c198ba6720b52: 'cuts that floor flat' is a verb here, the glossary row is the noun; the text has the finite verb of the same root, 'ჭრის'. (other sense: cut)
- `site/content` a428e6e71e738254: 'the cone cuts' is a verb here, the glossary row is the noun; the text has the finite verb of the same root, 'ჭრის'. (other sense: cut)
- `site/content` 9ceec604effa4ced: 'is cut' is a verb here, the glossary row is the noun; the text has the finite verb of the same root, 'იჭრება' (twice). (other sense: cut)
- `site/content` cf0862074cd6beee: The text already uses the glossary word: 'ჭრის ნებართვას' has 'ჭრის', the genitive of 'ჭრა', which the checker missed.
- `site/content` b28e777358247b65: Chamfer here is only the name of the app operation (sketch Chamfer, Model Chamfer, next to Deburr), which stays in English; no chamfer on the part is meant. (other sense: chamfer)
- `site/content` f7dcbfba8e3cf529: 2D Chamfer is the name of the app operation, which stays in English; no chamfer on the part is meant. (other sense: chamfer)
- `site/content` 6ad45bafcccb0e24: Already uses the glossary word: 'ჭრის სიბრტყეში' (cut plane) has ჭრის, the genitive of ჭრა; 'cuts' is a verb and is translated with the verb ჭრის.
- `site/content` f39a3b040cf79fd5: Already uses the glossary word: 'ჭრის მიმართულებით' (in the cut direction) has ჭრის, the genitive of ჭრა; 'cuts' is a verb and is translated with the verb ჭრის.
- `site/content` 6fb1aea2116eff09: Already uses the glossary word: 'საკუთარი ჭრიდან' (out of its own cut) has ჭრიდან, a correct case form of ჭრა.
- `site/content` ae3a997f7c8bdf40: Already uses the glossary word: 'ჭრის პირველი დონის' (first cut level) has ჭრის, the genitive of ჭრა; 'the rings cut' is a verb and is translated with the verb ჭრიან.
- `site/content` 8b6368cce07d3222: "pitch" is already translated with the glossary word: "ერთ ბიჯზე" is the inflected form (-ზე) of "ბიჯი", in the thread pitch sense; the checker missed the inflection.
- `site/content` f3e799849c24c1a3: "plates" is already translated with the glossary word: "ფილებში" is the plural with -ში of "ფილა", in the flat part sense; the checker missed the inflection.
- `site/content` c593038ff0924f3c: "cuts one continuous helix" is the verb; the text has the verb form ჭრის of the same root as ჭრა. (other sense: cut)
- `site/content` 6827f453031da546: "cuts holes up to" is the verb; the text has the verb form ჭრის of the same root as ჭრა. (other sense: cut)
- `site/content` fd7933ddaaad1f07: "cuts the hole's axis" is the verb (ჭრის), and "uncut" is an adjective; wall is already there as კედლის, the genitive of კედელი, which the checker missed. (other sense: cut)
- `site/content` 6bec3b4761a539f0: "cuts one floor circle" is the verb; the text has the verb form ჭრის of the same root as ჭრა. (other sense: cut)
- `site/content` 9e149e04038ba048: "across every cut" is the noun and is already translated with the glossary word: ყოველი ჭრის is the genitive of ჭრა, which the checker missed.
- `site/content` 197b4188d5adbc2c: "cuts with" is the verb (ჭრის); "operation" occurs only inside the quoted program message, which must stay in English, so no Georgian word belongs there. (other sense: cut)
- `site/content` 7c770953acea5ff8: "it only cuts where" is the verb; the text has the verb form ჭრის of the same root as ჭრა. (other sense: cut)
- `site/content` 5b3fbdb4e9eb16f8: "a path that cuts one" is the verb; the text has the verb form ჭრის of the same root as ჭრა. (other sense: cut)
- `site/content` a07c6788fb0fb4eb: "the cut plane above" is already "ჭრის სიბრტყიდან"; ჭრის is the regular genitive of ჭრა (the stem vowel drops), which the checker missed.
- `site/content` b4894a2e1d5c142a: "the first cut" is already "პირველი ჭრის" and "earlier cuts" is "ადრინდელმა ჭრებმა"; both are regular inflections of ჭრა (genitive, plural ergative) that the checker missed.
- `site/content` 72c6b157eb5d8a7c: "cut" is only a verb here (the footprint is cut to the region, the pocket is cut past its open edge), not the noun of the glossary; the verb იჭრება is correct in both places. (other sense: cut)
- `site/content` b30797e86b554c70: "an earlier straight cut" is already "ადრინდელი სწორხაზოვანი ჭრის"; ჭრის is the regular genitive of ჭრა, which the checker missed.
- `site/content` be1190f0425486c3: Already uses the glossary word: ჭრის სიღრმეებიდან (genitive) and ჭრებს (dative plural) are inflections of ჭრა.
- `site/content` 5dc2548a4b3ee3c6: "cut" is a verb here (the lines cut; uncut), correctly given by the verb form ჭრის and the participle მოუჭრელს of the same root. (other sense: cut)
- `site/content` 48bb1ee53ddf1469: "cut into the raster" is a verb and means that the limits intrude on the raster, not a machining cut; იჭრება says this. (other sense: cut)
- `site/content` fdfbcab3bb82246a: Already uses the glossary word: კედლის is the regular genitive of კედელი (the stem vowel drops).
- `site/content` 02c6cf4aba73c5e0: Already uses the glossary word: კედლები is the regular plural of კედელი (the stem vowel drops).
- `site/content` 45a8e7a8e0b88515: Already uses the glossary word: კედლებზე is the plural of კედელი with the postposition -ზე.
- `site/content` f85df33819f96696: Already uses the glossary word: კედლებს is the dative plural of კედელი.
- `site/content` f36eac5c86dd7c67: Already uses the glossary word: კედლები is the regular plural of კედელი.
- `site/content` 740a3d6686d317d2: "is cut by both" is a passive verb, correctly given by the verb form იჭრება of the same root. (other sense: cut)
- `site/content` 615710fcae0dfe08: All flagged terms stand only inside straight-quoted program messages, which must stay in English; the only text outside the quotes is the heading, and it is translated.
- `site/content` 937510b5b7d28aeb: "cuts only those edges" is a verb here, and the text already has the matching form ჭრის of the glossary word ჭრა, which the checker missed.
- `site/content` a8ed6d9186228663: "plane" and "cut" occur only inside a quoted program message, which must stay in English; the sense is the glossary one, but there is no Georgian text where the words belong. (other sense: plane, cut)
- `site/content` 6ee07675cce83566: "Wire" occurs only in the operation name Wire Contour, which stays in English. (other sense: wire)
- `site/content` 91d1d52a52c3e7e6: "before you cut" is already ჭრის დაწყებამდე, with ჭრის the genitive of the glossary word ჭრა, which the checker missed; the other "cuts" is in a quoted English message.
- `site/content` e9b35d16b35a82b6: "for a wire cut" is already მავთულით ჭრისთვის, an inflection of the glossary word ჭრა that the checker missed.
- `site/content` a5581d0c7eeff23f: "verifies" is already translated with "ამოწმებს", the finite present form of the glossary verb შემოწმება (and "unverified" with "შეუმოწმებელია"); the checker missed the inflection.
- `site/content` 041c3e25b9b64c71: "cuts" is already translated with "ჭრის", the finite present form of the glossary verb ჭრა; the checker missed the inflection.
- `site/content` c054d8ce4837a2a2: "Cut" occurs only in the wire's product name Berco Cut, which stays as it is. (other sense: cut)
- `site/content` 274195dc5a3db251: "Actual datum" is the work zero set on the machine, not a reference feature that dimensions are measured from; ბაზა would be the wrong sense, and სამუშაო კოორდინატთა სათავე is right. (other sense: datum)
- `site/content` fe04e633ce2e499a: The text already uses the glossary word: ზომები is the nominative plural of ზომა.
- `site/content` 59b618fed81d4535: "Cut" occurs only in the wire's product name Berco Cut; "cutoffs" is a separate term, translated as მოჭრები. (other sense: cut)
- `site/content` 6e075a15e660a388: "Cut" occurs only in the wire's product name Cobra Cut D; "cutoffs" is a separate term, translated as მოჭრები. Outside this flag: "work" is left in English in "work-იც" and needs a look. (other sense: cut)
- `site/content` fdbfbef695f4aa1a: The text already uses the glossary word: ჭრისთვის is an inflection of ჭრა; the quoted program message stays in English.
- `site/content` de1f1fcf5524f3e8: The text already uses the glossary word: ჭრისთვის in "ღია ჭრისთვის" (for an open cut) is an inflection of ჭრა.
- `site/content` 816d00e94844b902: wall: already uses "კედლის", the regular genitive of the glossary word კედელი (the stem vowel drops), which the checker missed.
- `site/content` eb83dd88f21d0d41: cut: "cuts the stock" is already "ნამზადს ჭრის", the present tense form of the glossary word ჭრა, which the checker missed.
- `site/content` 7e20ec005ee97d2d: wall: already uses "ოთხივე კედლის", the regular genitive of the glossary word კედელი (the stem vowel drops), which the checker missed.
- `site/content` 08a39c675b61b7ef: Already uses the glossary word: კედლისკენ is an inflection of კედელი (the stem vowel drops).
- `site/content` d791476ba5ae901b: Already uses the glossary word: კედლის is the genitive of კედელი (the stem vowel drops).
- `site/content` acd14d30a4b16908: Already uses the glossary word: ჭრის in ჭრის მიმართულება (cut direction) is the genitive of ჭრა.
- `site/content` d9c4dc551af584f2: Already uses the glossary word: ფურცლიდან is an inflection of ფურცელი (the stem vowel drops), here sheet stock.
- `site/content` 9d4fba4596d912af: Here cut is only a verb (to cut, it cuts, are cut), not the noun; the text uses verb forms of the same root: გამოსაჭრელი, ჭრის, იჭრება. (other sense: cut)
- `site/content` ddbc6f5077eab1c9: Already uses the glossary word: ფურცლის is the genitive of ფურცელი (the stem vowel drops), here sheet stock.
- `site/content` 7acd7bbd232beef1: Already uses the glossary word: ჭრის in ჭრის მიწოდება (cut feed) is the genitive of ჭრა.
- `site/content` 5862e7240ec984d7: Already uses the glossary word: ფურცლის is the genitive of ფურცელი (the stem vowel drops), here sheet stock.
- `site/content` cdd1d85e12c36688: Already uses the glossary words: ფურცლის is the genitive of ფურცელი (vowel dropped), ჭრის is the genitive of ჭრა.
- `site/content` 853c821ca8d15037: Already uses the glossary words: ჭრისთვის is an inflection of ჭრა, ფურცლის is the genitive of ფურცელი.
- `site/content` 5697fe8bb7283602: Already uses the glossary word: ჭრის (ჭრის მიმართულება) is the genitive of ჭრა.
- `site/content` 4831e0a629b2c417: Already uses the glossary word: ჭრის (პლაზმური ჭრის) is the genitive of ჭრა.
- `site/content` 9ef4c3f12c516ec6: Already uses the glossary word: ფილის is the genitive of ფილა.
- `site/content` 28adb0c52fe2992f: Already uses the glossary words: ჭრის is the genitive of ჭრა, ფილის is the genitive of ფილა.
- `site/content` 4e49f787bf1ee3a1: Already uses the glossary word: ფილიდან (from plate) is an inflection of ფილა.
- `site/content` 339e865a48cf9056: Already uses the glossary word: ჭრისას (when cutting) is an inflection of ჭრა; the other places use the verb of the same root.
- `site/content` 08062638b8473207: Already uses the glossary word: ფილის is the genitive of ფილა.
- `site/content` cff443764aa666e0: Already uses the glossary word: ჭრის (ჭრის სიმაღლე) is the genitive of ჭრა.
- `site/content` ef31afe5b5e0787b: Already uses the glossary word: ჭრის (ჭრის მიწოდება) is the genitive of ჭრა.
- `site/content` 023186168f3c2d3c: Already uses the glossary words: ფილის is the genitive of ფილა, ჭრის (ჭრის მიწოდების) is the genitive of ჭრა.
- `site/content` 23e24e45b6f5c6f9: cut: already uses the glossary word in the genitive, 'მისი ჭრის გასწვრივ' (ჭრა -> ჭრის); the checker missed the inflection.
- `site/content` 6b3f339d8605929c: plate: already uses the glossary word in the genitive, 'ფილის კიდისა' (ფილა -> ფილის); the checker missed the inflection.
- `site/content` 9dd4d59dd0d7a341: cut: already uses the glossary word in the genitive, 'ჭრის გასწვრივ' and 'ჭრის მიწოდების' (ჭრა -> ჭრის).
- `site/content` e831bc0d3caf817a: cut: a passive verb here ('a corner is cut at Corner feed'), correctly translated with the verb 'იჭრება' of the same root; the glossary word is the noun. (other sense: cut)
- `site/content` cd5db6d55d7c9d67: cut: already uses the glossary word in the genitive, 'ჭრის ბოლო ... მონაკვეთი' (ჭრა -> ჭრის).
- `site/content` 96b7619012ad56be: cut: already uses the glossary word in the genitive, 'ჭრის იმ მონაკვეთზე' (ჭრა -> ჭრის).
- `site/content` 8cd19f1cd4c7e7aa: plate: already uses the glossary word in the genitive, 'ფილის ზედა მხარეს' (ფილა -> ფილის).
- `site/content` a9e1b8ebe996fa19: cut: already uses the glossary word in the genitive, 'ჭრის თანამიმდევრობისა' and 'ჭრების გადაკვეთის' (ჭრა -> ჭრის, ჭრების).
- `site/content` 0893372640a65315: slot: already uses the glossary word in the dative, 'ღარს' (ღარი -> ღარს). cut: a verb here ('bridged by the offset, not cut'), correctly translated with the verb 'იჭრება'. (other sense: cut)
- `site/content` 2825d8b55ec82fd0: cut: the noun in 'cut order' already uses the glossary word in the genitive, 'ჭრის თანამიმდევრობა'; the other uses are verbs ('იჭრება', 'ჭრის').
- `site/content` 3b027cfe8e84545d: cut: already uses the glossary word in the genitive, 'ჭრის ტრაექტორია' and 'ჭრის სიბრტყის'. plate: already in the genitive, 'ფილის ქვედა მხარე'.
- `site/content` 15f1585288fb788f: cut: a verb here ('The operation cuts nothing'), correctly translated with the verb 'არაფერს ჭრის'; the glossary word is the noun. (other sense: cut)
- `site/content` 4d265cc6581a1fbf: cut: a verb here ('It cuts nothing'), correctly translated with the verb 'არაფერს ჭრის'; the glossary word is the noun. (other sense: cut)
- `site/content` 89549f2872840243: The text already uses the glossary word: "კედლის" is the regular genitive of "კედელი" (the stem vowel drops), which the checker missed.
- `site/content` 4b38ce655ea152b8: "operation" occurs only inside the quoted program message, which stays in English; the prose says "kind", translated as სახეობა. (other sense: operation)
- `site/content` 480bc88d36c2a633: "stock" is only in "stock to leave" and "stock to remove": the allowance and the material to cut away, not the raw blank; ნამეტი and მასალა are right, ნამზადი would be wrong. (other sense: stock)
- `site/content` f53a6fa6f4efb6de: The text already uses the glossary word: კედლებსა is the dative plural of კედელი, with the regular loss of the stem vowel.
- `site/content` 6cb54d05cf66a689: "is cut" is a passive verb here, not the noun; იჭრება is the correct verb form from the same root as ჭრა. (other sense: cut)
- `site/content` 33cf44bf810836a8: "stock" is only in "stock to leave" and "stock to remove": the allowance and the material to cut away, not the raw blank; ნამეტი and მასალა are right, ნამზადი would be wrong. (other sense: stock)
- `site/content` ef7338366cc94560: The text already uses the glossary word: ჭრის is the genitive of ჭრა (ჭრის წინ = before the cut).
- `site/content` c83e0986ea649140: The text already uses the glossary word: ჭრის is the genitive of ჭრა (ჭრის შემდეგ = after the cut).
- `site/content` bb4b3bec4b851110: "cut off" and "cuts a stub off" are verbs here, not the noun for a cutting action; the text uses the verb forms მოჭრილ and ჭრის of the same root. (other sense: cut)
- `site/content` 28f3ec060be600f3: Already uses the glossary word: ჭრის (in "ჭრის წინ და შემდეგ") is the genitive of ჭრა.
- `site/content` 2747db1078ede722: "cut" is a verb here (the cycles cut each depth once); the text uses the verb form ჭრიან of the same root. (other sense: cut)
- `site/content` eef167928871126b: Already uses the glossary word: ბიჯს is the dative of ბიჯი.
- `site/content` b21a2b2f6479f3b6: Already uses the glossary word: ღარში is ღარი with the ending for "into".
- `site/content` cb2f5180fbd4bce0: Already uses the glossary word: კედლის is the genitive of კედელი, with the regular vowel loss.
- `site/content` 6363a8b3cc487e32: Already uses the glossary word: ჭრის in "ჭრის მიმართულება" is the genitive of ჭრა.
- `site/content` 1c2b0dca11f3a64f: Already uses the glossary word: ფურცლის is the genitive of ფურცელი, with the regular vowel loss.
- `site/content` 3d0b0b72f2977829: Already uses the glossary word: ფურცლიდან is ფურცელი with the ending for "out of", with the regular vowel loss.
- `site/content` c4fb3bda4407365f: "to cut" and "it cuts" are verbs here, not the noun; the text uses მოსაჭრელი and the verb ჭრის of the same root. (other sense: cut)
- `site/content` 75e51b9e1799d22e: Already uses the glossary word: ფურცლის is the genitive of ფურცელი, with the regular vowel loss.
- `site/content` f7fbc1e91b025612: Already uses the glossary word: ფურცლის is the genitive of ფურცელი (the stem vowel drops), in the sheet stock sense.
- `site/content` de860f3aac72b491: Already uses both glossary words: ჭრის is the genitive of ჭრა, and ფურცლის is the genitive of ფურცელი.
- `site/content` 7bd77d0863e0af4b: Already uses both glossary words: ჭრისთვის and ჭრის are inflections of ჭრა, and ფურცლის is the genitive of ფურცელი.
- `site/content` 8790e08bc8ad6e3a: Already uses the glossary word: ჭრის (in ჭრის გარეშე, without cutting) is the genitive of ჭრა.
- `site/content` 76d507d7c3fe1cdc: Already uses the glossary word: ჭრის (in ჭრის წესი, how to cut) is the genitive of ჭრა; საჭრელი (to be cut) is from the same root.
- `site/content` 779d9cf0e212473d: Already uses the glossary word: ჭრით (by cutting) is the instrumental of ჭრა.
- `site/content` 6a97b4688cdee799: Already uses the glossary word: ხედს is the dative of ხედი, which is also the right word for the 3D view of the app.
- `site/content` da320e8f344edf69: Already uses the glossary word: ჭრისა (in the cut and rapid lengths) is the long genitive of ჭრა.
- `site/content` afffd6258e72640e: Already uses the glossary word: ჭრის (in ჭრის სიღრმე, depth of cut) is the genitive of ჭრა.
- `site/content` 35c6b8461c72abb3: Already uses the glossary word: ფურცლების is the genitive plural of ფურცელი (the stem vowel drops), and the text correctly says to convert inch data to millimetres.
- `site/content` 32e72649706a9664: Already uses the glossary word: ჭრის is the genitive of ჭრა ('before the start of cutting').
- `site/content` 9b6864575d50481f: The text already uses the glossary word: ზომები is the nominative plural of ზომა (measured size).
- `site/content` e809952c012b47f3: "Standalone tool" is a software program, not a cutting tool; პროგრამა (standalone tool) is clear, and ინსტრუმენტი/იარაღი would read as a cutting tool here. (other sense: tool)
- `site/content` 8dc040b863184b6c: The text already uses the glossary word: შეამოწმეთ is the imperative of the verb whose verbal noun is შემოწმება.
- `site/content` 63558435973c3763: The text already uses the glossary word: შეამოწმეთ is the imperative of the verb whose verbal noun is შემოწმება.
- `site/content` 6cc92139deffca5e: "part" here is a portion of the message text (ნაწილი), not a workpiece, so დეტალი would be wrong; "dimensions" is already translated with the glossary word: ზომებს is the dative plural of ზომა (the final ა drops before -ებ-). (other sense: part)
- `site/content` 9829c1b4d21071dc: Already uses the glossary word: ჭრის is the genitive of ჭრა ("ჭრის ყველა დონეზე" = at every cut level).
- `site/content` ccb7d5303b6be154: Already uses the glossary word: ჭრებს is the dative plural of ჭრა ("წინა ჭრებს" = previous cuts).
- `site/content` c80d636522e2151e: Already uses the glossary word: ზომები is the nominative plural of ზომა.
- `site/content` 171dc6929582bbb2: Already uses the glossary word: კედლები is the regular plural of კედელი (the stem vowel ე drops).
- `site/content` 7b8f33a8b712356c: Already uses the glossary word: კედლებს is the dative plural of კედელი (the stem vowel ე drops).
- `site/content` 531a69df64bf8362: Already uses the glossary word: ჭრისთვის is the regular benefactive form of ჭრა (the final -ა drops), which the checker missed.
- `site/content` 9e84c67cfdafabc4: Already uses the glossary word: ჭრის is the regular genitive of ჭრა (the final -ა drops), which the checker missed.
- `site/content` ca98eee57338e26f: "cuts the stock" and "not cut yet" are verb forms, not the noun for one cut; the text has the matching verb forms ჭრის and მოუჭრელ, from the same root as ჭრა. (other sense: cut)
- `site/content` c0dfc4d273410842: "any part of the stock" means a portion of the stock, not a finished workpiece; ნაწილი is right and დეტალი would be wrong. (other sense: part)
- `site/content` 16b775f54dd06156: "this operation's cuts" is already ამ ოპერაციის ჭრების, the genitive plural of the glossary word ჭრა, which the checker missed; "cut into" is a verb, translated ჩაჭრიდა.
- `site/content` 2dbe613e215c0af1: Already uses the glossary word: 'კედლები' is the regular nominative plural of 'კედელი' (the stem vowel drops), which the checker missed.
- `site/content` a68e806ff756c0b7: Already uses the glossary word: 'კედლებისას' is an inflected plural of 'კედელი' (the stem vowel drops), which the checker missed.
- `site/content` f604ba96eb9d7e91: The text already uses the glossary word: "ჭრის თანამიმდევრობისა" (cut order) has "ჭრის", the regular genitive of "ჭრა", which the checker missed.
- `site/content` 15e98d062d9b4cc5: The text already uses the glossary word: "ჭრის თანამიმდევრობა" (cut order) has "ჭრის", the regular genitive of "ჭრა", which the checker missed.
- `site/content` fb915bd8b4b8ba32: Already uses the glossary word: "მოხაზულობის ჭრისთვის" (To cut the outline) is an inflected form of ჭრა, and "ჭრის" (cuts a shape) is its verb form; the checker missed the inflection.
- `site/content` 5b942dde3818f1d4: Already uses the glossary word: "3D ხედს" (3D view) is the dative of ხედი; the checker missed the inflection.
- `site/content` ac4cf21136572844: The text already has "ხედში" (in the view), a correct inflection of the glossary word "ხედი" that the checker missed; the English means the app's 3D view, not a drawing projection, and the same word fits. (other sense: view)
- `site/content` ad49b7854b9a0d82: "Stock" is only the name of the app page ("the Stock page"), which stays in English; the raw block is not mentioned. (other sense: stock)
- `site/content` 819b3de316c246da: "Stock" is only the name of the app page, which stays in English; "cut" is already translated with the glossary word: "ჭრის ნებართვას" has the genitive of ჭრა, which the checker missed. (other sense: stock)
- `site/content` fdf5f766864746be: "verify" is already translated with the glossary word: "შეამოწმეთ" is the imperative of the verb whose verbal noun is შემოწმება, which the checker missed.
- `site/content` 95e45f7665d5e576: Already uses the glossary word ჭრა in inflected forms the checker missed: ჭრის (genitive singular), ჭრების (genitive plural), ჭრები (nominative plural).
- `site/content` 86d80ab4af3c3068: Already uses the glossary word ხედი in the dative: ახალ ხედში (in the new view); the checker missed the inflection.
- `site/content` 2448520df567962d: "cuts nothing" is a verb here, not the noun of the glossary; არაფერს ჭრის is the correct finite verb of the same root as ჭრა. (other sense: cut)
- `site/content` e43a951767aa378c: "cut" is already translated with the glossary word: "ჭრისა" is the genitive of "ჭრა" (cut lengths); the checker missed the inflection.
- `site/content` bf3e9511b3cfe5cb: "cut" is already translated with the glossary word: "ჭრისა" and "ჭრის დრო" are the genitive of "ჭრა" (cut time); the checker missed the inflection.
- `site/content` b767009c371ce6be: Both glossary words are already there in the dative: "რიგს" from "რიგი" (order) and "ხედს" from "ხედი" (view); they also fit the list order and list view meant here.
- `site/content` d5c6b3fa7eededc2: "cut" is a verb here (the cutters cut an undercut), while the glossary row means the noun; the text already has the matching verb form ჭრის of ჭრა. (other sense: cut)
- `site/content` bcfb250d3f4cdcbf: The text already uses the glossary word: ზომებს (საკუთარ ზომებს) is the dative plural of ზომა, which the checker missed.
- `site/content` 8c6f13abb552d84f: "cut feed" is already "ჭრის მიწოდებას" (and "cutting-data" is "ჭრის მონაცემების"); "ჭრის" is the regular genitive of the glossary word "ჭრა", which the checker missed.
- `site/content` 4fcf5f959fd61298: "კუთხვილის ბიჯებს" is the plural dative of the glossary word ბიჯი (thread pitches); the checker missed the inflection.
- `site/content` 07187487b9c526e0: "ზომები" is the plural of the glossary word ზომა (dimensions); the checker missed the inflection.
- `site/content` e0cc2bc586a22b2d: "ფილები" is the plural of the glossary word ფილა (plates); the checker missed the inflection.
- `site/content` 26dc4a4c813ff4c1: "clamp" is a verb here (the jaws clamp across Y or X), correctly translated with the verb მოუჭიროს; the glossary words name a clamping device. (other sense: clamp)
- `site/content` 12597bc5f3fc4349: "რამდენიმე ზომის მიხედვით" has the genitive of the glossary word ზომა (dimensions; singular after რამდენიმე); the checker missed the inflection.
- `site/content` 2aa76d08b931e040: cut: the text already uses ჭრით (twice), the instrumental of the glossary word ჭრა, which the checker missed; clamp: a verb here (stock to clamp), not the clamping device, and მოსაჭერად says that correctly. (other sense: clamp)

## Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 508 uses, 440 ok, 40 other sense, 28 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 6024 uses, 5274 ok, 441 other sense, 309 violations.

These are the numbers after the corrections of 2026-12-26. The list of flags above is from the run. The flags that came with
the corrections were not judged one by one; part of them are names of the app that now stand in English.

## Time and tokens

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 103 | 458 | 3827865 | 4238155 | 1342996 | 29.17 | 117 |
| glossary | 90 | 360 | 736433 | 1388898 | 84729 | 7.87 | 13 |
| read1 | 103 | 412 | 2775394 | 3380803 | 210231 | 27.09 | 29 |
| read2 | 103 | 412 | 2694886 | 3356140 | 163201 | 25.50 | 24 |
| retry | 28 | 112 | 271596 | 485634 | 33699 | 1.47 | 4 |
| wordlist | 8 | 152 | 577515 | 2635378 | 185057 | 10.88 | 32 |

Wall time: 2026-12-23 19:22 PST to 2026-12-23 23:25 PST. List price is what the tokens would cost on the API; the run used a subscription.

## State when these pages came to main (2026-12-26)

Compared with NeoTech/Camcraft `6656284c99`: the English of 25 of the 75 pages has changed since this translation, and
these pages still say what the older English said. The other 50 are up to date. Nothing was translated again. Each page of
the site names the CamCraft commit that it was translated from; the site has no other mark for a page that is behind.

| Page | Segments whose English changed or is new |
|---|---:|
| `site/content/developers/crates.md` | 1 |
| `site/content/guide/automate/cli.md` | 7 |
| `site/content/guide/automate/mcp.md` | 5 |
| `site/content/guide/check-and-post/machines.md` | 5 |
| `site/content/guide/check-and-post/posting.md` | 12 |
| `site/content/guide/fundamentals/post-and-machine.md` | 1 |
| `site/content/guide/getting-started/first-4axis-part.md` | 5 |
| `site/content/guide/getting-started/first-continuous-4axis-part.md` | 5 |
| `site/content/guide/getting-started/first-run.md` | 23 |
| `site/content/guide/getting-started/keyboard-and-mouse.md` | 2 |
| `site/content/guide/getting-started/workflows.md` | 10 |
| `site/content/guide/multi-axis/operations-multiaxis.md` | 6 |
| `site/content/guide/operations/_index.md` | 3 |
| `site/content/guide/operations/operations-2d.md` | 10 |
| `site/content/guide/operations/operations-3d.md` | 13 |
| `site/content/guide/operations/operations-probing.md` | 1 |
| `site/content/guide/operations/operations-turning.md` | 1 |
| `site/content/guide/reference/glossary.md` | 1 |
| `site/content/guide/reference/units-and-coordinates.md` | 1 |
| `site/content/guide/reference/windows-troubleshooting.md` | 2 |
| `site/content/guide/set-up/setups.md` | 1 |
| `site/content/guide/set-up/tools.md` | 12 |
| `site/content/guide/set-up/workholding.md` | 11 |
| `docs/user-guide/start-options.md` | 1 |
| `docs/user-guide/vendor-fixtures.md` | 1 |

The table "Numbers" says that 29 segments of `site/content` are still refused. None is open: `check` at the source commit
gives 0 segments missing in both parts.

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
| 2, all 150 segments | 1 / 2 / 7 / 4 |
| 3, 26 safety paragraphs | 0 / 0 / 0 / 0 |
| 4, final pass | 0 / 1 / 0 / 0 |

Class A:

- `48cae51c`: "Nothing carries the part" said nothing rests on the part; now nothing supports it from below.

Class B:

- `5b4707d5`: "Reads incomplete" said the operation is read incompletely; now shown as incomplete. Ridge also used the word for edge.
- `42780d53`: "Also" was on the cutter, not the hand; hand was a bare "direction", now cutting direction.
- `54bd2f2c`: 'the reader' is the program parser, not the human reader.

### Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 0 uses, 0 ok, 0 other sense, 0 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 0 uses, 0 ok, 0 other sense, 0 violations.
- Violations in the segments of this run: 0.

Open for a native reader: Work offset is *ნამზადის ნულოვანი წერტილი* on the site; the rules suggest a word for the work datum. Vise jaws have two words.

This is not a native review. Tokens and time were not recorded.

## Third run (2026-12-30)

CamCraft's pages changed between `bd18d80c22` (the commit of the release v0.34.0) and `d4955b89a2`. The run refreshed `docs/user-guide` only: the wire EDM page (`agie-wire-edm.md`) has one new paragraph (the round corners of a STEP solid are written as arcs) and one changed one (an opening of straight walls must be convex, and the facets of a mesh pass when they are long enough). `plan` gave the 2 segments of this page; every other paragraph is as it was. The pages are built from `d4955b89a2`, and the count after the run shows 0 pages behind for this language.

1. Draft by qwen4 (labs-q1610-qwen4), with the rules of the language and the old translation of each paragraph.
2. The tool's checks: `apply` (tokens, numbers, code, links, glossary), then `build` and `check`: 0 page errors, 0 segments missing.
3. Meaning read by the agent of the run, each translation beside the English. No correction came out of it.
4. No glossary flag in the segments of this run, and no new word decision, so `rules.d/ka.md` is unchanged.

This is not a native review. Tokens and time were not recorded.

## Meaning read of the wire EDM update (2027-01-01)

Checked `docs/user-guide/agie-wire-edm.md` against CamCraft `main` (`485ba2026f`, 2027-01-02): no upstream text change since `d4955b89a2`. Both changed paragraphs of the 2026-12-30 run (`6c595ab1` and `809aaedb`) were read beside the English for numbers, units, limits, glossary terms, kept English names and `rules.d/ka.md`, and the user-guide pages were rebuilt from `485ba2026f`.

Corrections applied through `plan`, `apply`, `build` and `check` (left `reviewed: no`):

- 6c595ab1: fixed truncated "თითოეული რკა" -> "თითოეულ რკალს" ("each arc") and "როგორც Wire Contour-ს აქვს" -> "როგორც ამას Wire Contour აკეთებს".
- 809aaedb: "უხეში კუთხეები" -> "უხეში დამუშავების კუთხეები" (matching "უხეში დამუშავების წანაცვლება").

Check of `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 0 uses, 0 ok, 0 declared another sense, 0 violations.

This is not a native review. Tokens and time were not recorded.
